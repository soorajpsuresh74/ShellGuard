mod core;
mod login;

use axum::{
    routing::post,
    Router,
};
use login::user_repository::UserRepository;
use login::auth_service::AuthService;
use login::auth_controller;
use neo4rs::Graph;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    // 1. Initialize Database
    let graph = Arc::new(Graph::new("neo4j://localhost:7687", "neo4j", "password").await.expect("Failed to connect to Neo4j"));

    // 2. Initialize Schema
    core::schemas::init_schema::init_schema(&graph).await.expect("Failed to initialize schema");

    // 3. Initialize Layers
    let user_repo = UserRepository::new(graph.clone());
    let auth_service = AuthService::new(user_repo);

    // 4. Build Router
    let app = Router::new()
        .route("/api/login", post(auth_controller::login))
        .route("/api/refresh", post(auth_controller::refresh))
        .route("/api/logout", post(auth_controller::logout)) 
        .with_state(auth_service);
    

    // 5. Run Server
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();
    // println!("Server running on http://localhost:8080");
    axum::serve(listener, app).await.unwrap();
}