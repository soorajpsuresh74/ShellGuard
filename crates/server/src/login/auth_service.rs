use std::sync::Arc;
use super::user_repository::UserRepository;
use super::models::{LoginRequest, LoginResponse};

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
        let _user = self.repo.find_by_username(&req.username).await
            .ok_or("User not found")?;

        // 2. Validate Password (TODO: Use Argon2 verify here)
        if req.password != "password" {
            return Err("Invalid credentials".to_string());
        }

        // 3. Generate Token (TODO: Generate real JWT)
        Ok(LoginResponse {
            token: "fake-jwt-token-123".to_string(),
        })
    }
}