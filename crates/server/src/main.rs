mod login;

use axum::{
    routing::post,
    Router,
};
use login::user_repository::UserRepository;
use login::auth_service::AuthService;
use login::auth_controller;

#[tokio::main]
async fn main() {
    // 1. Initialize Layers
    let user_repo = UserRepository::new();
    let auth_service = AuthService::new(user_repo);

    // 2. Build Router
    let app = Router::new()
        .route("/api/login", post(auth_controller::login))
        .with_state(auth_service);

    // 3. Run Server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    // println!("Server running on http://localhost:8080");
    axum::serve(listener, app).await.unwrap();
}