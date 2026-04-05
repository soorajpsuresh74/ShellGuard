use reqwest::blocking::Client;
use common::models::{LoginRequest, LoginResponse};

use crate::configs::Config;
use crate::utils::api::{ApiError, get_api_url};

pub fn login_user(
    config: &Config,
    username: &str,
    password: &str,
) -> Result<LoginResponse, ApiError> {
    let url = get_api_url(config);
    let endpoint = format!("{}/login", url);
    let client = Client::new();

    let payload = LoginRequest {
        username: username.to_string(),
        password: password.to_string(),
    };

    let response = client
        .post(&endpoint)
        .json(&payload)
        .send()
        .map_err(|e| ApiError {
            status: 0,
            message: format!("Failed to send login request: {}", e),
        })?;

    if response.status().is_success() {
        let body: LoginResponse = response.json().map_err(|e| ApiError {
            status: 0,
            message: format!("Invalid response: {}", e),
        })?;

        Ok(body)
    } else {
        let status = response.status().as_u16();
        let text = response.text().unwrap_or_else(|_| "Unknown error".to_string());

        Err(ApiError {
            status,
            message: text,
        })
    }
}
