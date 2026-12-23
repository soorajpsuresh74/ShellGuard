use axum::{
    extract::Form,
    response::{Html, IntoResponse},
    routing::{get, post},
    Router,
};
use axum_extra::extract::cookie::{Cookie, CookieJar};
use tokio::net::TcpListener;
use leptos::ssr::render_to_string;
use leptos::*;
use std::net::SocketAddr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

mod app;
mod api;
mod pages;

use app::App;

#[derive(serde::Deserialize)]
struct LoginForm {
    username: String,
    password: String,
}

fn render_app(
    user: Option<common::models::UserDto>,
    tenant: Option<String>,
    expires_at: Option<u64>,
    message: Option<String>,
) -> Html<String> {
    Html(render_to_string(move |cx| view! { cx, <App user=user tenant=tenant expires_at=expires_at message=message /> }))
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
    render_app(None, None, None, Some("Please sign in to access the dashboard.".to_string()))
}

async fn login_submit(jar: CookieJar, Form(form): Form<LoginForm>) -> impl IntoResponse {
    match api::login(&form.username, &form.password).await {
        Ok(response) => {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or(Duration::from_secs(0))
                .as_secs();
            let expires_at = now + response.expires_in;

            let jar = jar
                .add(Cookie::build(("refresh_token", response.refresh_token.clone())).http_only(true).path("/").build())
                .add(Cookie::build(("username", response.user.username.clone())).path("/").build())
                .add(Cookie::build(("user_id", response.user.id.clone())).path("/").build())
                .add(Cookie::build(("tenant", response.tenant.clone())).path("/").build())
                .add(Cookie::build(("expires_at", expires_at.to_string())).path("/").build());

            (jar, render_app(Some(response.user), Some(response.tenant), Some(expires_at), None))
        }
        Err(error) => (jar, render_app(None, None, None, Some(error))),
    }
}

async fn dashboard_page(jar: CookieJar) -> impl IntoResponse {
    let username = jar.get("username").map(|cookie| cookie.value().to_string());
    let user_id = jar.get("user_id").map(|cookie| cookie.value().to_string());
    let tenant = jar.get("tenant").map(|cookie| cookie.value().to_string());
    let refresh_token = jar.get("refresh_token").map(|cookie| cookie.value().to_string());
    let expires_at = jar
        .get("expires_at")
        .and_then(|cookie| cookie.value().parse::<u64>().ok());

    let mut jar = jar;
    let message;

    if let (Some(username), Some(user_id), Some(tenant), Some(refresh_token), Some(expires_at)) =
        (username, user_id, tenant, refresh_token, expires_at)
    {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::from_secs(0))
            .as_secs();

        let mut current_expires_at = expires_at;
        if now >= expires_at.saturating_sub(60) {
            match api::refresh(&refresh_token).await {
                Ok(refresh_response) => {
                    current_expires_at = now + refresh_response.expires_in;
                    jar = jar
                        .add(Cookie::build(("refresh_token", refresh_response.refresh_token)).http_only(true).path("/").build())
                        .add(Cookie::build(("expires_at", current_expires_at.to_string())).path("/").build());
                    message = Some("Your session was refreshed automatically.".to_string());
                }
                Err(err) => {
                    jar = jar
                        .remove(Cookie::build(("refresh_token", "")).build())
                        .remove(Cookie::build(("username", "")).build())
                        .remove(Cookie::build(("user_id", "")).build())
                        .remove(Cookie::build(("tenant", "")).build())
                        .remove(Cookie::build(("expires_at", "")).build());
                    return (jar, render_app(None, None, None, Some(format!(
                        "Session refresh failed: {}. Please log in again.",
                        err,
                    ))));
                }
            }
        } else {
            message = None;
        }

        let user = common::models::UserDto {
            id: user_id,
            username,
        };

        (jar, render_app(Some(user), Some(tenant), Some(current_expires_at), message))
    } else {
        (jar, render_app(None, None, None, Some("Please log in to see the dashboard.".to_string())))
    }
}

async fn logout_submit(jar: CookieJar) -> impl IntoResponse {
    let refresh_token = jar.get("refresh_token").map(|cookie| cookie.value().to_string());
    let jar = jar
        .remove(Cookie::build(("refresh_token", "")).build())
        .remove(Cookie::build(("username", "")).build())
        .remove(Cookie::build(("user_id", "")).build())
        .remove(Cookie::build(("tenant", "")).build())
        .remove(Cookie::build(("expires_at", "")).build());

    if let Some(refresh_token) = refresh_token {
        let _ = api::logout(&refresh_token).await;
    }

    (jar, render_app(None, None, None, Some("You have been logged out.".to_string())))
}
