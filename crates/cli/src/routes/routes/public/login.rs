use reqwest::blocking::Client;
use serde::Deserialize;

use crate::configs::Config;
use crate::utils::api::{ApiError, get_api_url};

pub fn login_user(config: &Config, username: &str, password: &str) -> Result<(String, String), ApiError> {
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
        access_token: String,
        refresh_token: String,
    }

    if response.status().is_success() {
        let body: LoginResponse = response
            .json()
            .map_err(|e| ApiError {
                status: 0,
                message: format!("Invalid response: {}", e),
            })?;

        Ok((body.access_token, body.refresh_token))
    } else {
        let status = response.status().as_u16();
        let text = response.text().unwrap_or("Unknown error".to_string());

        Err(ApiError { status, message: text })
    }
}