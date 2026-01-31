//! Authentication Domain Service
//!
//! Contains business logic for authentication operations:
//! - Password hashing and verification
//! - JWT token generation and validation

use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use shellguard_common::errors::CommonError;
use shellguard_common::models::{TokenResponse, User};

/// Secret key for JWT signing (should be loaded from config)
const JWT_SECRET: &[u8] = b"your-256-bit-secret-key-for-development";

/// Authentication service containing business logic
#[derive(Clone, Debug)]
pub struct AuthService {
    jwt_secret: &'static [u8],
    jwt_issuer: String,
    jwt_expires_in: i64,
}

impl AuthService {
    /// Create a new authentication service instance
    pub fn new() -> Self {
        Self {
            jwt_secret: JWT_SECRET,
            jwt_issuer: "shellguard".to_string(),
            jwt_expires_in: 3600, // 1 hour
        }
    }

    /// Hash a password using bcrypt
    pub fn hash_password(password: &str) -> Result<String, CommonError> {
        bcrypt::hash(password, 12).map_err(|e| {
            CommonError::InternalError(format!("Failed to hash password: {}", e))
        })
    }

    /// Verify a password against a hash
    pub fn verify_password(password: &str, hash: &str) -> Result<bool, CommonError> {
        bcrypt::verify(password, hash).map_err(|e| {
            CommonError::AuthenticationError(format!("Password verification failed: {}", e))
        })
    }

    /// Generate access and refresh tokens for a user
    pub fn generate_tokens(&self, user: &User) -> Result<TokenResponse, CommonError> {
        let now = Utc::now();
        let expires_in = self.jwt_expires_in;

        // Access token claims
        let access_claims = AccessTokenClaims {
            sub: user.id.to_string(),
            username: user.username.clone(),
            email: user.email.clone(),
            role: user.role.clone(),
            iat: now.timestamp() as u64,
            exp: (now + Duration::seconds(expires_in)).timestamp() as u64,
            iss: self.jwt_issuer.clone(),
        };

        // Refresh token claims (longer expiration)
        let refresh_claims = RefreshTokenClaims {
            sub: user.id.to_string(),
            iat: now.timestamp() as u64,
            exp: (now + Duration::days(7)).timestamp() as u64,
            iss: self.jwt_issuer.clone(),
        };

        // Encode tokens
        let access_token = encode(
            &Header::new(Algorithm::HS256),
            &access_claims,
            &EncodingKey::from_secret(self.jwt_secret),
        )
        .map_err(|e| CommonError::TokenError(format!("Failed to encode access token: {}", e)))?;

        let refresh_token = encode(
            &Header::new(Algorithm::HS256),
            &refresh_claims,
            &EncodingKey::from_secret(self.jwt_secret),
        )
        .map_err(|e| CommonError::TokenError(format!("Failed to encode refresh token: {}", e)))?;

        Ok(TokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: expires_in as u64,
        })
    }

    /// Validate and decode an access token
    pub fn validate_token(&self, token: &str) -> Result<AccessTokenClaims, CommonError> {
        let decoding_key = DecodingKey::from_secret(self.jwt_secret);
        
        let token_data = decode::<AccessTokenClaims>(
            token,
            &decoding_key,
            &Validation::new(Algorithm::HS256),
        )
        .map_err(|e| CommonError::TokenError(format!("Invalid token: {}", e)))?;

        Ok(token_data.claims)
    }

    /// Refresh an access token using a refresh token
    pub fn refresh_access_token(&self, refresh_token: &str) -> Result<TokenResponse, CommonError> {
        // Validate the refresh token
        let decoding_key = DecodingKey::from_secret(self.jwt_secret);
        
        let token_data = decode::<RefreshTokenClaims>(
            refresh_token,
            &decoding_key,
            &Validation::new(Algorithm::HS256),
        )
        .map_err(|e| CommonError::TokenError(format!("Invalid refresh token: {}", e)))?;

        // Get user ID from refresh token claims
        let user_id = token_data.claims.sub;

        // TODO: Retrieve user from database
        // let user = AuthService::find_by_id(&user_id).await?
        //     .ok_or_else(|| CommonError::NotFoundError("User not found".to_string()))?;

        // Create a mock user from the token
        let mock_user = User {
            id: uuid::Uuid::parse_str(&user_id).map_err(|_| CommonError::TokenError("Invalid user ID".to_string()))?,
            username: "demo_user".to_string(),
            email: "demo@example.com".to_string(),
            password_hash: String::new(),
            role: shellguard_common::models::UserRole::User,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };

        self.generate_tokens(&mock_user)
    }
}

/// Claims structure for JWT access tokens
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct AccessTokenClaims {
    pub sub: String,       // Subject (user ID)
    pub username: String,
    pub email: String,
    pub role: shellguard_common::models::UserRole,
    pub iat: u64,          // Issued at
    pub exp: u64,          // Expiration time
    pub iss: String,       // Issuer
}

/// Claims structure for JWT refresh tokens
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct RefreshTokenClaims {
    pub sub: String,       // Subject (user ID)
    pub iat: u64,          // Issued at
    pub exp: u64,          // Expiration time
    pub iss: String,       // Issuer
}

/// Convenience function to hash a password
pub fn hash_password(password: &str) -> Result<String, CommonError> {
    AuthService::hash_password(password)
}

/// Convenience function to verify a password
pub fn verify_password(password: &str, hash: &str) -> Result<bool, CommonError> {
    AuthService::verify_password(password, hash)
}

