//! ShellGuard Server - Entry Point
//!
//! This is the main entry point for the IAM Backend server.
//! It sets up the HTTP server with all routes and middleware.

use actix_cors::Cors;
use actix_web::{http::header, web, App, HttpServer};
use dotenv::dotenv;
use tracing::{info, level_filters::LevelFilter};
use tracing_subscriber::fmt;

mod api;
mod config;
mod domain;
mod infra;

use crate::api::auth::{health_check, login, register};
use crate::config::AppConfig;
use crate::domain::auth::AuthService;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    // Initialize logging
    fmt()
        .with_max_level(LevelFilter::INFO)
        .with_target(false)
        .init();

    // Load configuration from .env file
    dotenv().ok();
    let config = AppConfig::from_env().expect("Failed to load configuration");

    info!("Starting ShellGuard Server on {}:{}", config.host, config.port);

    // Initialize auth service
    let auth_service = web::Data::new(AuthService::new());

    // Create HTTP server
    HttpServer::new(move || {
        App::new()
            .app_data(auth_service.clone())
            // Configure CORS
            .wrap(
                Cors::default()
                    .allowed_origin(&config.frontend_url)
                    .allowed_methods(vec!["GET", "POST", "PUT", "DELETE"])
                    .allowed_headers(vec![header::AUTHORIZATION, header::CONTENT_TYPE])
                    .max_age(3600),
            )
            // Health check endpoint
            .service(health_check)
            // Auth routes
            .service(register)
            .service(login)
            // User routes (protected) - using service scope
            .service(
                web::scope("/api")
                    .service(api::users::get_users)
                    .service(api::users::get_user)
                    .service(api::users::update_user)
                    .service(api::users::delete_user)
            )
    })
    .bind((config.host.clone(), config.port))?
    .run()
    .await
}
