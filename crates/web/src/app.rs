use leptos::*;
use common::models::UserDto;
use crate::pages::{DashboardPage, LoginPage};


#[component]
pub fn App(cx: Scope, user: Option<UserDto>, tenant: Option<String>, expires_at: Option<u64>, message: Option<String>) -> impl IntoView {
    let css = r#"
        body { font-family: Arial, sans-serif; margin: 0; padding: 0; display: flex; justify-content: center; align-items: center; min-height: 100vh; background: #111; color: #eee; }
        .login-card, .dashboard-card { width: 360px; padding: 24px; border-radius: 12px; background: rgba(20, 20, 30, 0.95); box-shadow: 0 20px 60px rgba(0,0,0,0.35); }
        input, button { width: 100%; padding: 12px; margin: 8px 0; border-radius: 8px; border: 1px solid #444; background: #121218; color: #eee; }
        button { cursor: pointer; background: #5b6fff; border-color: #4b5df0; }
        .error { color: #ff6b6b; margin-top: 12px; }
    "#;

    view! { cx,
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <title>ShellGuard Web</title>
                <style>{css}</style>
            </head>
            <body>
                {move || if user.is_some() {
                    view! { cx, <DashboardPage user=user.clone() tenant=tenant.clone() expires_at=expires_at message=message.clone() /> }
                } else {
                    view! { cx, <LoginPage error=message.clone() /> }
                }}
            </body>
        </html>
    }
}
