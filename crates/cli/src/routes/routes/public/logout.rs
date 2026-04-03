use reqwest::blocking::Client;
use serde::Deserialize;

use crate::configs::Config;
use crate::utils::api::{ApiError, get_api_url};

struct User{
    
}


pub fn logout_user(config: &Config, refresh_token: &str) -> Result<(), ApiError> {
    let url = format!("{}/logout", get_api_url(config));
    let client = Client::new();

    let response = client
        .post(&url)
        .json(&serde_json::json!({ "refresh_token": refresh_token }))
        .send()
        .map_err(|e| ApiError { status: 0, message: format!("Failed to send logout request: {}", e) })?;

    if response.status().is_success() {
        Ok(())
    } else {
        let status = response.status().as_u16();
        let text = response.text().unwrap_or_else(|_| "Unknown error".to_string());
        Err(ApiError { status, message: text })
    }
}