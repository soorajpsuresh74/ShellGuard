use axum::http::{header::RETRY_AFTER, HeaderValue};
use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use shellguard_core::auth::models::*;
use shellguard_core::auth::service::AuthService;

/// Wrapper so we can implement axum's `IntoResponse` for a core error type.
pub struct ApiError(AuthError);

impl From<AuthError> for ApiError {
    fn from(e: AuthError) -> Self {
        Self(e)
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, msg) = match self.0 {
            AuthError::InvalidCredentials => (StatusCode::UNAUTHORIZED, "Invalid username or password"),
            AuthError::InvalidRefreshToken => (StatusCode::UNAUTHORIZED, "Invalid or expired refresh token"),
            AuthError::Busy => {
                let mut res =
                    (StatusCode::SERVICE_UNAVAILABLE, Json(json!({ "error": "Server busy, retry shortly" })))
                        .into_response();
                res.headers_mut().insert(RETRY_AFTER, HeaderValue::from_static("1"));
                return res;
            }
            AuthError::Internal(e) => {
                // Never leak internals to the client; keep the detail in the server log.
                tracing::error!("internal error: {e}");
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error")
            }
        };
        (status, Json(json!({ "error": msg }))).into_response()
    }
}

pub async fn login(
    State(s): State<AuthService>,
    Json(req): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    Ok(Json(s.login(req).await?))
}

pub async fn refresh(
    State(s): State<AuthService>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<RefreshResponse>, ApiError> {
    Ok(Json(s.refresh(req).await?))
}

pub async fn logout(
    State(s): State<AuthService>,
    Json(req): Json<RefreshRequest>,
) -> Result<Json<serde_json::Value>, ApiError> {
    s.logout(req).await?;
    Ok(Json(json!({ "message": "Logged out successfully" })))
}
