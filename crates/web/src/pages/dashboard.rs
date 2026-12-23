use leptos::*;
use common::models::UserDto;

#[component]
pub fn DashboardPage(
    cx: Scope,
    user: Option<UserDto>,
    tenant: Option<String>,
    expires_at: Option<u64>,
    message: Option<String>,
) -> impl IntoView {
    let username = move || user.as_ref().map(|u| u.username.clone()).unwrap_or_else(|| "Guest".to_string());
    let tenant_name = move || tenant.clone().unwrap_or_else(|| "Unknown tenant".to_string());
    let expires_text = move || {
        if let Some(ts) = expires_at {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            let remaining = ts.saturating_sub(now);
            format!("Expires in {} minute(s)", remaining / 60)
        } else {
            "Expiry unknown".to_string()
        }
    };
    let message_text = move || message.clone().unwrap_or_default();

    view! { cx,
        <div class="dashboard-card">
            <h1>"ShellGuard Dashboard"</h1>
            <p>{format!("Welcome, {}", username())}</p>
            <p>{format!("Tenant: {}", tenant_name())}</p>
            <p>{format!("Session status: {}", expires_text())}</p>
            <p>{message_text()}</p>
            <form method="post" action="/logout">
                <button type="submit">"Logout"</button>
            </form>
        </div>
    }
}
