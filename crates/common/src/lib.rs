//! ShellGuard Common Library
//! Shared types, errors, and utilities for the ShellGuard project.

pub mod errors;
pub mod models;

/// Re-export commonly used types for convenience.
pub use errors::CommonError;
pub use models::{LoginRequest, RegisterRequest, TokenResponse, User, UserResponse};

