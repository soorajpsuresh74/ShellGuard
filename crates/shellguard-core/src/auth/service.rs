use std::sync::Arc;

use super::models::*;
use crate::domain::RefreshOutcome;
use crate::security::password::{hash_password_async, HashingPool};
use crate::security::tokens::{hash_refresh_token, now_secs, TokenService};
use crate::store::Store;

#[derive(Clone)]
pub struct AuthService {
    store: Arc<dyn Store>,
    tokens: TokenService,
    hashing: HashingPool,
    /// Verified against when the username doesn't exist, so response time doesn't reveal valid usernames.
    dummy_hash: Arc<String>,
}

impl AuthService {
    pub async fn new(
        store: Arc<dyn Store>,
        tokens: TokenService,
        hashing: HashingPool,
    ) -> Result<Self, String> {
        let dummy_hash = hash_password_async("shellguard-dummy-password".into()).await?;
        Ok(Self { store, tokens, hashing, dummy_hash: Arc::new(dummy_hash) })
    }

    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse, AuthError> {
        let user = self.store.find_user_by_username(&req.username).await.map_err(AuthError::Internal)?;

        let hash =
            user.as_ref().map(|u| u.password_hash.clone()).unwrap_or_else(|| (*self.dummy_hash).clone());
        let ok = self.hashing.verify(req.password, hash).await.map_err(|_| AuthError::Busy)?;

        let user = match user {
            Some(u) if ok => u,
            _ => {
                tracing::warn!(username = %req.username, "failed login attempt");
                return Err(AuthError::InvalidCredentials);
            }
        };

        let (access_token, refresh_token) = self.issue_pair(&user).await?;
        tracing::info!(user_id = %user.id, "login succeeded");
        Ok(LoginResponse {
            access_token,
            refresh_token,
            expires_in: self.tokens.access_ttl_secs,
            tenant: user.tenant_name.clone(),
            user: UserDto { id: user.id, username: user.username },
        })
    }

    pub async fn refresh(&self, req: RefreshRequest) -> Result<RefreshResponse, AuthError> {
        let hash = hash_refresh_token(&req.refresh_token);
        let outcome =
            self.store.redeem_refresh_token(&hash, now_secs() as i64).await.map_err(AuthError::Internal)?;

        match outcome {
            RefreshOutcome::Redeemed(user) => {
                let (access_token, refresh_token) = self.issue_pair(&user).await?;
                Ok(RefreshResponse { access_token, refresh_token, expires_in: self.tokens.access_ttl_secs })
            }
            RefreshOutcome::Reused => {
                tracing::warn!("refresh token reuse detected; all sessions for the user were revoked");
                Err(AuthError::InvalidRefreshToken)
            }
            RefreshOutcome::Expired | RefreshOutcome::NotFound => Err(AuthError::InvalidRefreshToken),
        }
    }

    pub async fn logout(&self, req: RefreshRequest) -> Result<(), AuthError> {
        self.store
            .revoke_refresh_token(&hash_refresh_token(&req.refresh_token))
            .await
            .map_err(AuthError::Internal)
    }

    async fn issue_pair(&self, user: &crate::domain::User) -> Result<(String, String), AuthError> {
        let access = self.tokens.issue_access_token(user).map_err(AuthError::Internal)?;
        let refresh = self.tokens.new_refresh_token();
        let expires_at = (now_secs() + self.tokens.refresh_ttl_secs) as i64;
        self.store
            .save_refresh_token(&user.id, &hash_refresh_token(&refresh), expires_at)
            .await
            .map_err(AuthError::Internal)?;
        Ok((access, refresh))
    }
}
