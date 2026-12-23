//! Pure domain types. Nothing here knows about HTTP or any database.

#[derive(Debug, Clone)]
pub struct User {
    pub id: String,
    pub username: String,
    pub email: String,
    pub password_hash: String,
    pub tenant_id: String,
    pub tenant_name: String,
    pub role_id: Option<String>,
}

/// Outcome of trying to redeem a refresh token.
#[derive(Debug)]
pub enum RefreshOutcome {
    /// Token was valid and has now been consumed; issue a replacement.
    Redeemed(User),
    /// Token exists but was already used: likely theft. All sessions of the user were revoked.
    Reused,
    Expired,
    NotFound,
}
