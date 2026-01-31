use config::{Config as ConfigBuilder, ConfigError, Environment, File};
use std::net::Ipv4Addr;

#[derive(Debug, Clone)]
pub struct AppConfig {
    /// Server host to bind to
    pub host: Ipv4Addr,
    /// Server port to listen on
    pub port: u16,
    /// Database connection URL
    pub database_url: String,
    /// Redis connection URL
    pub redis_url: String,
    /// Frontend URL for CORS
    pub frontend_url: String,
    /// JWT secret key
    pub jwt_secret: String,
    /// JWT token expiration in seconds
    pub jwt_expires_in: u64,
    /// JWT issuer
    pub jwt_issuer: String,
    /// bcrypt cost factor for password hashing
    pub bcrypt_cost: u32,
}

impl AppConfig {
    /// Load configuration from environment variables.
    ///
    /// # Panics
    ///
    /// Panics if required environment variables are not set.
    pub fn from_env() -> Result<Self, ConfigError> {
        // Use config crate for proper environment variable handling
        let cfg = ConfigBuilder::builder()
            .add_source(File::with_name(".env").required(false))
            .add_source(Environment::default().separator("__"))
            .build()?;

        Ok(Self {
            host: cfg
                .get_string("host")
                .map(|s| s.parse().unwrap_or_else(|_| Ipv4Addr::LOCALHOST))
                .unwrap_or_else(|_| Ipv4Addr::LOCALHOST),
            port: cfg
                .get::<u16>("port")
                .unwrap_or(8080),
            database_url: cfg
                .get_string("DATABASE_URL")
                .expect("DATABASE_URL must be set"),
            redis_url: cfg
                .get_string("REDIS_URL")
                .expect("REDIS_URL must be set"),
            frontend_url: cfg
                .get_string("FRONTEND_URL")
                .unwrap_or_else(|_| "http://localhost:3000".to_string()),
            jwt_secret: cfg
                .get_string("JWT_SECRET")
                .expect("JWT_SECRET must be set"),
            jwt_expires_in: cfg
                .get::<u64>("JWT_EXPIRES_IN")
                .unwrap_or(3600),
            jwt_issuer: cfg
                .get_string("JWT_ISSUER")
                .unwrap_or_else(|_| "shellguard".to_string()),
            bcrypt_cost: cfg
                .get::<u32>("BCRYPT_COST")
                .unwrap_or(12),
        })
    }
}

