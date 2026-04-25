use crate::core::security::generate_valid_token::UserToken;
use std::sync::Arc;

use super::models::{LoginRequest, LoginResponse, RefreshRequest, RefreshResponse};
use super::user_repository::UserRepository;
use argon2::password_hash::PasswordHash;
use argon2::{Argon2, PasswordVerifier};

#[derive(Clone)]
pub struct AuthService {
    repo: Arc<UserRepository>,
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed_hash) => {
            match Argon2::default().verify_password(password.as_bytes(), &parsed_hash) {
                Ok(_) => true,
                Err(e) => {
                    println!("Password verification error: {:?}", e);
                    false
                }
            }
        }
        Err(e) => {
            println!("Password hash parse error: {:?}", e);
            false
        }
    }
}

impl AuthService {
    pub fn new(repo: UserRepository) -> Self {
        Self {
            repo: Arc::new(repo),
        }
    }
    // TODO: connection between the generate token
    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse, String> {
        // 1. Fetch the user by username
        let user = self.repo.find_by_username(&req.username).await;
        
        // TODO: Add the userInfo lik tenant name for better JWT

        if let Some(user_found) = user {
            // 2. Compute a new hash of the input password (for debug purposes only)
            println!("Verifying password for user '{}'", &user_found.username);
            if verify_password(&req.password, &user_found.password_hash) {
                // clone fields we still need after moving `user_found`
                let user_id = user_found.id.clone();
                let username = user_found.username.clone();

                let (user_token, expiry) = match UserToken::generate(user_found) {
                    Ok(result) => result,
                    Err(err) => {
                        println!("Token generation failed for user '{}': {}", username, err);
                        return Err(err);
                    }
                };

                // Save refresh token in graph DB separately as a node and relation
                let rt_value = user_token.generated_tokens.refresh_token.clone();
                self.repo
                    .save_refresh_token(&user_id, &rt_value, expiry.refresh_token as i64)
                    .await
                    .map_err(|e| format!("Failed to save refresh token: {}", e))?;

                return Ok(LoginResponse {
                    access_token: user_token.generated_tokens.token,
                    refresh_token: rt_value,
                    user: super::models::UserDto {
                        id: user_id,
                        username,
                    },
                    expires_in: expiry.token as u64,
                    tenant: "default".to_string(), // TODO: support multiple realms/tenants
                });
            } else {
                println!("Password verification failed for user '{}'", &user_found.username);
            }
        }

        // 5. Special case: first run with only one user
        if self.repo.count_users().await == 1 {
            return Err(
                "Login failed. On first run, use Username: 'admin', Password: 'admin'".to_string(),
            );
        }

        // 6. General login failure
        Err("Invalid username or password".to_string())
    }

    pub async fn refresh(&self, req: RefreshRequest) -> Result<RefreshResponse, String> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|e| format!("SystemTime error: {}", e))?
            .as_secs();

        let (user, refresh_token) = self
            .repo
            .find_refresh_token_owner(&req.refresh_token)
            .await
            .ok_or_else(|| "Refresh token not found".to_string())?;

        if refresh_token.expires_at < now {
            // Token expired, clean up
            let _ = self.repo.invalidate_refresh_token(&req.refresh_token).await;
            return Err("Refresh token expired".to_string());
        }

        // Optionally invalidate old refresh token and issue new one
        self.repo
            .invalidate_refresh_token(&req.refresh_token)
            .await
            .map_err(|e| format!("Failed to invalidate old refresh token: {}", e))?;

        let user_id = user.id.clone();
        let (new_user_token, new_expiry) = UserToken::generate(user)?;

        self.repo
            .save_refresh_token(&user_id, &new_user_token.generated_tokens.refresh_token, new_expiry.refresh_token as i64)
            .await
            .map_err(|e| format!("Failed to save new refresh token: {}", e))?;

        Ok(RefreshResponse {
            access_token: new_user_token.generated_tokens.token,
            refresh_token: new_user_token.generated_tokens.refresh_token,
            expires_in: new_expiry.token as u64,
        })
    }
    pub async fn logout(&self, req: RefreshRequest) -> Result<(), String> {
        self.repo
            .invalidate_refresh_token(&req.refresh_token)
            .await
            .map_err(|e| format!("Failed to invalidate refresh token: {}", e))
    }
}
