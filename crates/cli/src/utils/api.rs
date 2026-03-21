use crate::configs::Config;
use reqwest::blocking::Client;
use serde::Deserialize;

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

pub fn login_user(config: &Config, username: &str, password: &str) -> Result<String, ApiError> {
    let url = get_api_url(config);
    let endpoint = format!("{}/login", url);
    let client = Client::new();

    let response = client
        .post(&endpoint)
        .json(&serde_json::json!({
            "username": username,
            "password": password
        }))
        .send()
        .map_err(|e| ApiError {
            status: 0,
            message: format!("Failed to send login request: {}", e),
        })?;

    #[derive(Deserialize)]
    struct LoginResponse {
        token: String,
    }

    if response.status().is_success() {
        let _body: LoginResponse = response
            .json()
            .map_err(|e| ApiError {
                status: 0,
                message: format!("Invalid response: {}", e),
            })?;

        Ok("Login successful".to_string())
    } else {
        let status = response.status().as_u16();
        let text = response.text().unwrap_or("Unknown error".to_string());

        Err(ApiError {
            status,
            message: text,
        })
    }
}