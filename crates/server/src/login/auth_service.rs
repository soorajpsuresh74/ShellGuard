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

        if let Some(user_found) = user {
            // 2. Compute a new hash of the input password (for debug purposes only)
            if verify_password(&req.password, &user_found.password_hash) {
                // 4. Generate JWT tokens
                let (user_token, _expiry) = UserToken::generate(user_found.id.to_string());

                return Ok(LoginResponse {
                    access_token: user_token.generated_tokens.token,
                    refresh_token: user_token.generated_tokens.refresh_token,
                });
            } else {
                println!(
                    "Password verification failed for user '{}'",
                    user_found.username
                );
                println!("Provided password length: {}", req.password.len());
                println!("Stored hash length: {}", user_found.password_hash.len());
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
        // fake refresh validation
        if req.refresh_token == "fake-jwt-refresh-token-456" {
            Ok(RefreshResponse {
                access_token: "fake-jwt-access-token-789".to_string(),
                refresh_token: "fake-jwt-refresh-token-456".to_string(),
            })
        } else {
            Err("Invalid refresh token".to_string())
        }
    }
}
