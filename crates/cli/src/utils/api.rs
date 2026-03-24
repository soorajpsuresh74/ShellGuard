use crate::configs::Config;

#[derive(Debug)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "API error (status {}): {}", self.status, self.message)
    }
}

impl std::error::Error for ApiError {}

pub fn get_config() -> Config {
    let config = Config::new();
    // println!("Loaded configuration: {:?}", config);
    config
}

pub fn get_api_url(config: &Config) -> String {
    format!("{}://{}:{}/api", config.protocol, config.host, config.port)
}