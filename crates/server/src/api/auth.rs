// Authentication API handlers

use actix_web::{get, post, web, HttpResponse, Result};
use serde_json::json;
use shellguard_common::models::{LoginRequest, RegisterRequest};
use crate::domain::auth::AuthService;

#[get("/health")]
pub async fn health_check() -> Result<HttpResponse> {
    Ok(HttpResponse::Ok().json(json!({
        "status": "healthy",
        "service": "shellguard-server"
    })))
}

#[post("/auth/login")]
pub async fn login(
    req: web::Json<LoginRequest>,
    auth_service: web::Data<AuthService>,
) -> Result<HttpResponse> {
    // TODO: Implement actual login logic with database
    // For now, return a mock response
    let mock_user = shellguard_common::models::User {
        id: uuid::Uuid::new_v4(),
        username: req.username.clone(),
        email: format!("{}@example.com", req.username),
        password_hash: "".to_string(),
        role: shellguard_common::models::UserRole::User,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    match auth_service.generate_tokens(&mock_user) {
        Ok(tokens) => Ok(HttpResponse::Ok().json(tokens)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "error": e.to_string()
        }))),
    }
}

#[post("/auth/register")]
pub async fn register(
    req: web::Json<RegisterRequest>,
    auth_service: web::Data<AuthService>,
) -> Result<HttpResponse> {
    // TODO: Implement actual registration logic with database
    // For now, return a mock response
    let mock_user = shellguard_common::models::User {
        id: uuid::Uuid::new_v4(),
        username: req.username.clone(),
        email: req.email.clone(),
        password_hash: "".to_string(),
        role: shellguard_common::models::UserRole::User,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    match auth_service.generate_tokens(&mock_user) {
        Ok(tokens) => Ok(HttpResponse::Created().json(tokens)),
        Err(e) => Ok(HttpResponse::InternalServerError().json(json!({
            "error": e.to_string()
        }))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test;

    #[actix_web::test]
    async fn test_health_check() {
        let resp = health_check().await.unwrap();
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);
    }
}
