use leptos::*;
use common::models::UserDto;

#[component]
pub fn DashboardPage(cx: Scope, user: Option<UserDto>, message: Option<String>) -> impl IntoView {
    let username = move || user.as_ref().map(|u| u.username.clone()).unwrap_or_else(|| "Guest".to_string());
    let message_text = move || message.clone().unwrap_or_default();

    view! { cx,
        <div class="dashboard-card">
            <h1>"ShellGuard Dashboard"</h1>
            <p>{format!("Welcome, {}", username())}</p>
            <p>{message_text()}</p>
            <form method="post" action="/logout">
                <button type="submit">"Logout"</button>
            </form>
        </div>
    }
}
