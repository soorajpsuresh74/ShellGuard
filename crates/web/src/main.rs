use axum::{response::Html, routing::{get, post}, Router, extract::Form};
use tokio::net::TcpListener;
use leptos::ssr::render_to_string;
use leptos::*;
use std::net::SocketAddr;

mod app;
mod api;
mod pages;

use app::App;

#[derive(serde::Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(login_page))
        .route("/login", post(login_submit))
        .route("/dashboard", get(dashboard_page))
        .route("/logout", post(logout_submit));

    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Web UI running at http://{}", addr);
    let listener = TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn login_page() -> Html<String> {
    Html(render_to_string(|cx| view! { cx, <App user=None message=None /> }))
}

async fn login_submit(Form(form): Form<LoginForm>) -> Html<String> {
    match api::login(&form.username, &form.password).await {
        Ok(response) => Html(render_to_string(|cx| view! { cx, <App user=Some(response.user) message=None /> })),
        Err(error) => Html(render_to_string(|cx| view! { cx, <App user=None message=Some(error) /> })),
    }
}

async fn dashboard_page() -> Html<String> {
    Html(render_to_string(|cx| view! { cx, <App user=None message=Some("Please log in to see the dashboard".to_string()) /> }))
}

async fn logout_submit() -> Html<String> {
    Html(render_to_string(|cx| view! { cx, <App user=None message=Some("You have been logged out.".to_string()) /> }))
}
