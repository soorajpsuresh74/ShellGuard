// User management API handlers

use actix_web::{delete, get, put, web, HttpResponse, Result};
use serde_json::json;
use shellguard_common::models::UserResponse;

#[get("/users")]
pub async fn get_users() -> Result<HttpResponse> {
    // TODO: Implement actual user retrieval from database
    // For now, return mock data
    let mock_users = vec![
        UserResponse {
            id: uuid::Uuid::new_v4(),
            username: "admin".to_string(),
            email: "admin@example.com".to_string(),
            role: shellguard_common::models::UserRole::Admin,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        },
        UserResponse {
            id: uuid::Uuid::new_v4(),
            username: "user".to_string(),
            email: "user@example.com".to_string(),
            role: shellguard_common::models::UserRole::User,
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        },
    ];

    Ok(HttpResponse::Ok().json(mock_users))
}

#[get("/users/{id}")]
pub async fn get_user(path: web::Path<uuid::Uuid>) -> Result<HttpResponse> {
    let user_id = path.into_inner();
    // TODO: Implement actual user retrieval by ID
    // For now, return mock data
    let mock_user = UserResponse {
        id: user_id,
        username: "mockuser".to_string(),
        email: "mock@example.com".to_string(),
        role: shellguard_common::models::UserRole::User,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
    };

    Ok(HttpResponse::Ok().json(mock_user))
}

#[put("/users/{id}")]
pub async fn update_user(path: web::Path<uuid::Uuid>, req: web::Json<serde_json::Value>) -> Result<HttpResponse> {
    let user_id = path.into_inner();
    // TODO: Implement actual user update logic
    // For now, return success
    Ok(HttpResponse::Ok().json(json!({
        "id": user_id,
        "message": "User updated successfully",
        "data": req
    })))
}

#[delete("/users/{id}")]
pub async fn delete_user(path: web::Path<uuid::Uuid>) -> Result<HttpResponse> {
    let user_id = path.into_inner();
    // TODO: Implement actual user deletion logic
    // For now, return success
    Ok(HttpResponse::Ok().json(json!({
        "id": user_id,
        "message": "User deleted successfully"
    })))
}

#[cfg(test)]
mod tests {
    use super::*;
    use actix_web::test;

    #[actix_web::test]
    async fn test_get_users() {
        let resp = get_users().await.unwrap();
        assert_eq!(resp.status(), actix_web::http::StatusCode::OK);
    }
}
