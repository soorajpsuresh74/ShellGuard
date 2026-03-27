use reqwest::blocking::Client;
use serde::Deserialize;

use crate::configs::Config;
use crate::utils::api::{ApiError, get_api_url};

pub fn refresh_token(config: &Config, refresh_token: &str) -> Result<(String, String), ApiError> {
    let url = format!("{}/refresh", get_api_url(config));
    let client = Client::new();

    let response = client
        .post(&url)
        .json(&serde_json::json!({ "refresh_token": refresh_token }))
        .send()
        .map_err(|e| ApiError { status: 0, message: format!("Failed to send refresh request: {}", e) })?;

    #[derive(Deserialize)]
    struct RefreshResponse {
        access_token: String,
        refresh_token: String,
    }

    if response.status().is_success() {
        let body: RefreshResponse = response
            .json()
            .map_err(|e| ApiError { status: 0, message: format!("Invalid refresh response: {}", e) })?;

        Ok((body.access_token, body.refresh_token))
    } else {
        let status = response.status().as_u16();
        let text = response.text().unwrap_or_else(|_| "Unknown error".to_string());
        Err(ApiError { status, message: text })
    }
}
