//! Runtime configuration. Everything comes from environment variables so the
//! same binary runs unchanged in Docker, systemd or a dev shell.
//!
//! | Variable                       | Default                | Meaning                                   |
//! |--------------------------------|------------------------|-------------------------------------------|
//! | `SHELLGUARD_BIND`              | `0.0.0.0:8080`         | listen address                            |
//! | `SHELLGUARD_DATA_DIR`          | `./data`               | directory for the database and key files  |
//! | `SHELLGUARD_JWT_SECRET`        | generated + persisted  | token signing secret (min 32 chars)       |
//! | `SHELLGUARD_ADMIN_PASSWORD`    | generated, logged once | initial admin password (first run only)   |
//! | `SHELLGUARD_ISSUER`            | `http://localhost:8080`| `iss` claim                               |
//! | `SHELLGUARD_ACCESS_TTL_SECS`   | `900`                  | access token lifetime                     |
//! | `SHELLGUARD_REFRESH_TTL_SECS`  | `604800`               | refresh token lifetime                    |
//! | `SHELLGUARD_HASH_CONCURRENCY`  | `min(cores, 4)`        | max simultaneous password hashes (~19 MiB each) |
//! | `SHELLGUARD_HASH_QUEUE_MS`     | `2000`                 | how long a login may wait for a slot before 503 |

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use rand::RngCore;

#[derive(Clone)]
pub struct Config {
    pub bind: String,
    pub data_dir: PathBuf,
    pub jwt_secret: String,
    pub admin_password: Option<String>,
    pub issuer: String,
    pub access_ttl_secs: u64,
    pub refresh_ttl_secs: u64,
    pub hash_concurrency: usize,
    pub hash_queue_ms: u64,
}

impl Config {
    pub fn load() -> Result<Self, String> {
        let data_dir = PathBuf::from(env::var("SHELLGUARD_DATA_DIR").unwrap_or_else(|_| "./data".into()));
        fs::create_dir_all(&data_dir)
            .map_err(|e| format!("cannot create data dir {}: {e}", data_dir.display()))?;

        let jwt_secret = match env::var("SHELLGUARD_JWT_SECRET") {
            Ok(s) if s.len() >= 32 => s,
            Ok(_) => return Err("SHELLGUARD_JWT_SECRET must be at least 32 characters".into()),
            Err(_) => load_or_create_secret(&data_dir.join("jwt.secret"))?,
        };

        Ok(Self {
            bind: env::var("SHELLGUARD_BIND").unwrap_or_else(|_| "0.0.0.0:8080".into()),
            data_dir,
            jwt_secret,
            admin_password: env::var("SHELLGUARD_ADMIN_PASSWORD").ok().filter(|p| !p.is_empty()),
            issuer: env::var("SHELLGUARD_ISSUER").unwrap_or_else(|_| "http://localhost:8080".into()),
            access_ttl_secs: parse_env("SHELLGUARD_ACCESS_TTL_SECS", 900),
            refresh_ttl_secs: parse_env("SHELLGUARD_REFRESH_TTL_SECS", 7 * 24 * 3600),
            hash_concurrency: parse_env("SHELLGUARD_HASH_CONCURRENCY", default_hash_concurrency() as u64)
                .max(1) as usize,
            hash_queue_ms: parse_env("SHELLGUARD_HASH_QUEUE_MS", 2000),
        })
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("shellguard.db")
    }
}

fn default_hash_concurrency() -> usize {
    std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).min(4)
}

fn parse_env(name: &str, default: u64) -> u64 {
    env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Reads the signing secret from `path`, creating a fresh random one on first run.
fn load_or_create_secret(path: &Path) -> Result<String, String> {
    if let Ok(existing) = fs::read_to_string(path) {
        let existing = existing.trim().to_string();
        if existing.len() >= 32 {
            return Ok(existing);
        }
    }
    let mut bytes = [0u8; 48];
    rand::rngs::OsRng.fill_bytes(&mut bytes);
    let secret = URL_SAFE_NO_PAD.encode(bytes);
    fs::write(path, &secret).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    restrict_permissions(path);
    tracing::info!("generated a new signing secret at {}", path.display());
    Ok(secret)
}

#[cfg(unix)]
fn restrict_permissions(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
}

#[cfg(not(unix))]
fn restrict_permissions(_path: &Path) {}
