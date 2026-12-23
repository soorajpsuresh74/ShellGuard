//! Storage abstraction. The rest of the server only sees this trait, so adding
//! Postgres later means adding one file, not touching the auth logic.

use async_trait::async_trait;

use crate::domain::{RefreshOutcome, User};

pub type StoreResult<T> = Result<T, String>;

#[async_trait]
pub trait Store: Send + Sync + 'static {
    async fn find_user_by_username(&self, username: &str) -> StoreResult<Option<User>>;
    async fn user_count(&self) -> StoreResult<i64>;

    /// Creates the first tenant, the Admin role/permissions and the admin user.
    /// Does nothing (returns `false`) if any user already exists.
    async fn bootstrap_admin(&self, username: &str, email: &str, password_hash: &str) -> StoreResult<bool>;

    /// Stores only the *hash* of a refresh token.
    async fn save_refresh_token(&self, user_id: &str, token_hash: &str, expires_at: i64) -> StoreResult<()>;
    /// Atomically marks the token used. Reuse of a used token revokes the user's sessions.
    async fn redeem_refresh_token(&self, token_hash: &str, now: i64) -> StoreResult<RefreshOutcome>;
    async fn revoke_refresh_token(&self, token_hash: &str) -> StoreResult<()>;
}
