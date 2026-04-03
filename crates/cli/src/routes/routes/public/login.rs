use reqwest::blocking::Client;
use serde::Deserialize;

use crate::configs::Config;
use crate::utils::api::{ApiError, get_api_url};

#[derive(Deserialize)]
pub struct UserDto {
    pub id: String,
    pub username: String,
}
#[derive(Deserialize)]
pub struct LoginResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub user: UserDto,
}

pub fn login_user(
    config: &Config,
    username: &str,
    password: &str,
) -> Result<LoginResponse, ApiError> {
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

    if response.status().is_success() {
        let body: LoginResponse = response.json().map_err(|e| ApiError {
            status: 0,
            message: format!("Invalid response: {}", e),
        })?;

        Ok(body)
    } else {
        let status = response.status().as_u16();
        let text = response.text().unwrap_or("Unknown error".to_string());

        Err(ApiError {
            status,
            message: text,
        })
    }
}
