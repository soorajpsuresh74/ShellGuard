//! SQLite implementation of [`shellguard_core::store::Store`].
//!
//! Embedded and zero-setup: one file, no database server. The schema lives in
//! `schema.sql` and is applied idempotently on open.

use std::path::Path;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use rusqlite::{params, Connection, OptionalExtension};

use shellguard_core::domain::{RefreshOutcome, User};
use shellguard_core::security::new_id;
use shellguard_core::store::{Store, StoreResult};

const SCHEMA: &str = include_str!("schema.sql");

const USER_SELECT: &str = "
SELECT u.id, u.username, u.email, u.password_hash, u.tenant_id, t.name,
       (SELECT ur.role_id FROM user_roles ur WHERE ur.user_id = u.id ORDER BY ur.role_id LIMIT 1)
FROM users u JOIN tenants t ON t.id = u.tenant_id";

fn user_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<User> {
    Ok(User {
        id: row.get(0)?,
        username: row.get(1)?,
        email: row.get(2)?,
        password_hash: row.get(3)?,
        tenant_id: row.get(4)?,
        tenant_name: row.get(5)?,
        role_id: row.get(6)?,
    })
}

/// Embedded, zero-setup storage: one file, no separate database server.
#[derive(Clone)]
pub struct SqliteStore {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> StoreResult<Self> {
        let conn = Connection::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
        conn.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON; PRAGMA busy_timeout=5000;")
            .map_err(|e| e.to_string())?;
        conn.execute_batch(SCHEMA).map_err(|e| format!("schema: {e}"))?;
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }

    /// In-memory database, for tests.
    pub fn open_in_memory() -> StoreResult<Self> {
        let conn = Connection::open_in_memory().map_err(|e| e.to_string())?;
        conn.execute_batch("PRAGMA foreign_keys=ON;").map_err(|e| e.to_string())?;
        conn.execute_batch(SCHEMA).map_err(|e| format!("schema: {e}"))?;
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }

    /// Runs blocking SQLite work off the async runtime threads.
    async fn run<T, F>(&self, f: F) -> StoreResult<T>
    where
        T: Send + 'static,
        F: FnOnce(&mut Connection) -> rusqlite::Result<T> + Send + 'static,
    {
        let conn = self.conn.clone();
        tokio::task::spawn_blocking(move || {
            let mut guard = conn.lock().map_err(|_| "database lock poisoned".to_string())?;
            f(&mut guard).map_err(|e| e.to_string())
        })
        .await
        .map_err(|e| e.to_string())?
    }
}

fn now_secs() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

#[async_trait]
impl Store for SqliteStore {
    async fn find_user_by_username(&self, username: &str) -> StoreResult<Option<User>> {
        let username = username.to_string();
        self.run(move |c| {
            c.query_row(&format!("{USER_SELECT} WHERE u.username = ?1"), params![username], user_from_row)
                .optional()
        })
        .await
    }

    async fn user_count(&self) -> StoreResult<i64> {
        self.run(|c| c.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))).await
    }

    async fn bootstrap_admin(&self, username: &str, email: &str, password_hash: &str) -> StoreResult<bool> {
        let (username, email, hash) = (username.to_string(), email.to_string(), password_hash.to_string());
        self.run(move |c| {
            let tx = c.transaction()?;
            let count: i64 = tx.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0))?;
            if count > 0 {
                return Ok(false);
            }
            let now = now_secs();
            let (tenant, role, user) = (new_id(), new_id(), new_id());

            tx.execute(
                "INSERT INTO tenants (id, name, description, created_at) VALUES (?1, 'Administration', 'Administration tenant for core users', ?2)",
                params![tenant, now],
            )?;
            tx.execute(
                "INSERT INTO roles (id, tenant_id, name, description) VALUES (?1, ?2, 'Admin', 'Super Administrator')",
                params![role, tenant],
            )?;
            for (name, desc) in [
                ("DoAll", "Full access to administration operations"),
                ("ManageUsers", "Can manage user accounts"),
                ("ManagePolicies", "Can manage role policies and permissions"),
            ] {
                let pid = new_id();
                tx.execute(
                    "INSERT INTO permissions (id, name, description) VALUES (?1, ?2, ?3)",
                    params![pid, name, desc],
                )?;
                tx.execute(
                    "INSERT INTO role_permissions (role_id, permission_id) VALUES (?1, ?2)",
                    params![role, pid],
                )?;
            }
            tx.execute(
                "INSERT INTO users (id, tenant_id, username, email, password_hash, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?6)",
                params![user, tenant, username, email, hash, now],
            )?;
            tx.execute("INSERT INTO user_roles (user_id, role_id) VALUES (?1, ?2)", params![user, role])?;
            tx.commit()?;
            Ok(true)
        })
        .await
    }

    async fn save_refresh_token(&self, user_id: &str, token_hash: &str, expires_at: i64) -> StoreResult<()> {
        let (user_id, token_hash) = (user_id.to_string(), token_hash.to_string());
        self.run(move |c| {
            // Opportunistic cleanup keeps the table small without a background job.
            c.execute("DELETE FROM refresh_tokens WHERE expires_at < ?1", params![now_secs()])?;
            c.execute(
                "INSERT INTO refresh_tokens (token_hash, user_id, expires_at, used) VALUES (?1, ?2, ?3, 0)",
                params![token_hash, user_id, expires_at],
            )?;
            Ok(())
        })
        .await
    }

    async fn redeem_refresh_token(&self, token_hash: &str, now: i64) -> StoreResult<RefreshOutcome> {
        let token_hash = token_hash.to_string();
        self.run(move |c| {
            let tx = c.transaction()?;
            let row: Option<(String, i64, i64)> = tx
                .query_row(
                    "SELECT user_id, expires_at, used FROM refresh_tokens WHERE token_hash = ?1",
                    params![token_hash],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
                )
                .optional()?;

            let Some((user_id, expires_at, used)) = row else {
                return Ok(RefreshOutcome::NotFound);
            };

            if used != 0 {
                // A rotated token came back: assume it leaked and kill every session of this user.
                tx.execute("DELETE FROM refresh_tokens WHERE user_id = ?1", params![user_id])?;
                tx.commit()?;
                return Ok(RefreshOutcome::Reused);
            }
            if expires_at < now {
                tx.execute("DELETE FROM refresh_tokens WHERE token_hash = ?1", params![token_hash])?;
                tx.commit()?;
                return Ok(RefreshOutcome::Expired);
            }

            tx.execute("UPDATE refresh_tokens SET used = 1 WHERE token_hash = ?1", params![token_hash])?;
            let user = tx
                .query_row(&format!("{USER_SELECT} WHERE u.id = ?1"), params![user_id], user_from_row)
                .optional()?;
            tx.commit()?;
            Ok(match user {
                Some(u) => RefreshOutcome::Redeemed(u),
                None => RefreshOutcome::NotFound,
            })
        })
        .await
    }

    async fn revoke_refresh_token(&self, token_hash: &str) -> StoreResult<()> {
        let token_hash = token_hash.to_string();
        self.run(move |c| {
            c.execute("DELETE FROM refresh_tokens WHERE token_hash = ?1", params![token_hash])?;
            Ok(())
        })
        .await
    }
}
