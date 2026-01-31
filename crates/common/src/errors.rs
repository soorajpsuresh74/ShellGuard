//! Common error types for ShellGuard.

use thiserror::Error;

/// Result type alias using CommonError.
pub type CommonResult<T> = Result<T, CommonError>;

/// Unified error type for the ShellGuard application.
#[derive(Error, Debug)]
pub enum CommonError {
    #[error("Authentication failed: {0}")]
    AuthenticationError(String),

    #[error("Validation error: {0}")]
    ValidationError(String),

    #[error("Resource not found: {0}")]
    NotFoundError(String),

    #[error("Database error: {0}")]
    DatabaseError(String),

    #[error("Cache error: {0}")]
    CacheError(String),

    #[error("Email error: {0}")]
    EmailError(String),

    #[error("Configuration error: {0}")]
    ConfigError(String),

    #[error("Token error: {0}")]
    TokenError(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("Internal server error: {0}")]
    InternalError(String),
}

/// HTTP status codes for common errors.
impl CommonError {
    pub fn status_code(&self) -> u16 {
        match self {
            CommonError::AuthenticationError(_) => 401,
            CommonError::ValidationError(_) => 400,
            CommonError::NotFoundError(_) => 404,
            CommonError::DatabaseError(_) => 500,
            CommonError::CacheError(_) => 500,
            CommonError::EmailError(_) => 500,
            CommonError::ConfigError(_) => 500,
            CommonError::TokenError(_) => 401,
            CommonError::PermissionDenied(_) => 403,
            CommonError::InternalError(_) => 500,
        }
    }
}

