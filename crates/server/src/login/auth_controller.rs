use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use serde_json::json;
use super::models::{LoginRequest, RefreshRequest};
use super::auth_service::AuthService;

pub async fn login(
    State(service): State<AuthService>,
    Json(payload): Json<LoginRequest>,
) -> impl IntoResponse {

    println!("Login attempt for user: {}", payload.username);

    match service.login(payload).await {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(err) => (StatusCode::UNAUTHORIZED, Json(json!({ "error": err }))).into_response(),
    }
}

pub async fn refresh(
    State(service): State<AuthService>,
    Json(payload): Json<RefreshRequest>,
) -> impl IntoResponse {
    println!("Refresh token request");
    match service.refresh(payload).await {
        Ok(response) => (StatusCode::OK, Json(response)).into_response(),
        Err(err) => (StatusCode::UNAUTHORIZED, Json(json!({ "error": err }))).into_response(),
    }
}