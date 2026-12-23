//! HTTP layer: routing and request/response mapping only. Business logic lives in `shellguard-core`.

mod auth;
mod health;

use axum::{
    routing::{get, post},
    Router,
};
use shellguard_core::auth::service::AuthService;

pub fn router(auth: AuthService) -> Router {
    Router::new()
        .route("/healthz", get(health::healthz))
        .route("/api/login", post(auth::login))
        .route("/api/refresh", post(auth::refresh))
        .route("/api/logout", post(auth::logout))
        .with_state(auth)
}
