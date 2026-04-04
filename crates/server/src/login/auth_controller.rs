use axum::{extract::State, http::StatusCode, Json};
use serde_json::json;
use super::auth_service::AuthService;
use super::models::{LoginRequest, RefreshRequest, LoginResponse, RefreshResponse};

pub async fn login(
    State(service): State<AuthService>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, (StatusCode, Json<serde_json::Value>)> {
    println!("Login attempt for user: {}", payload.username);

    match service.login(payload).await {
        Ok(response) => Ok(Json(response)),
        Err(err) => {
            println!("Login failed: {}", err);
            Err((StatusCode::UNAUTHORIZED, Json(json!({ "error": err }))))
        }
    }
}

pub async fn refresh(
    State(service): State<AuthService>,
    Json(payload): Json<RefreshRequest>,
) -> Result<Json<RefreshResponse>, (StatusCode, Json<serde_json::Value>)> {
    println!("Refresh token request");
    match service.refresh(payload).await {
        Ok(response) => Ok(Json(response)),
        Err(err) => Err((StatusCode::UNAUTHORIZED, Json(json!({ "error": err })))),
    }
}

pub async fn logout(
    State(service): State<AuthService>,
    Json(payload): Json<RefreshRequest>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    println!("Logout attempt");
    println!("Received logout request");
    match service.logout(payload).await {
        Ok(_) => Ok(Json(json!({ "message": "Logged out successfully" }))),
        Err(err) => Err((StatusCode::UNAUTHORIZED, Json(json!({ "error": err })))),
    }
}