use common::models::{LoginRequest, LoginResponse, RefreshRequest, RefreshResponse};
use serde::Deserialize;

const API_BASE: &str = "http://127.0.0.1:8080/api";

pub async fn login(username: &str, password: &str) -> Result<LoginResponse, String> {
    let client = reqwest::Client::new();
    let payload = LoginRequest {
        username: username.to_string(),
        password: password.to_string(),
    };

    let response = client
        .post(format!("{}/login", API_BASE))
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Login request failed: {}", e))?;

    if response.status().is_success() {
        response.json().await.map_err(|e| format!("Failed to parse login response: {}", e))
    } else {
        let status = response.status().as_u16();
        let text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        Err(format!("{}: {}", status, text))
    }
}

pub async fn refresh(refresh_token: &str) -> Result<RefreshResponse, String> {
    let client = reqwest::Client::new();
    let payload = RefreshRequest {
        refresh_token: refresh_token.to_string(),
    };

    let response = client
        .post(format!("{}/refresh", API_BASE))
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Refresh request failed: {}", e))?;

    if response.status().is_success() {
        response.json().await.map_err(|e| format!("Failed to parse refresh response: {}", e))
    } else {
        let status = response.status().as_u16();
        let text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        Err(format!("{}: {}", status, text))
    }
}

pub async fn logout(refresh_token: &str) -> Result<(), String> {
    let client = reqwest::Client::new();
    let payload = RefreshRequest {
        refresh_token: refresh_token.to_string(),
    };

    let response = client
        .post(format!("{}/logout", API_BASE))
        .json(&payload)
        .send()
        .await
        .map_err(|e| format!("Logout request failed: {}", e))?;

    if response.status().is_success() {
        Ok(())
    } else {
        let status = response.status().as_u16();
        let text = response.text().await.unwrap_or_else(|_| "Unknown error".to_string());
        Err(format!("{}: {}", status, text))
    }
}
