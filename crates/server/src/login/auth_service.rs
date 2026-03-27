use std::sync::Arc;
use super::user_repository::UserRepository;
use super::models::{LoginRequest, LoginResponse, RefreshRequest, RefreshResponse};

#[derive(Clone)]
pub struct AuthService {
    repo: Arc<UserRepository>,
}

impl AuthService {
    pub fn new(repo: UserRepository) -> Self {
        Self {
            repo: Arc::new(repo),
        }
    }

    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse, String> {
        // 1. Validate User
        let user = self.repo.find_by_username(&req.username).await;

        // 2. Validate credentials
        if let Some(_user_found) = user {
            if req.password == "password" { // TODO: Use Argon2 verify here
                // 3. Generate Token
                return Ok(LoginResponse {
                    access_token: "fake-jwt-access-token-123".to_string(),
                    refresh_token: "fake-jwt-refresh-token-456".to_string(),
                });
            }
        }

        // 4. If login fails, check if it's the initial run and provide a helpful message.
        if self.repo.count_users().await == 1 {
            return Err("Login failed. On first run, use Username: 'admin', Password: 'password'".to_string());
        }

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