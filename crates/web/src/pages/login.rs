use leptos::*;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct LoginForm {
    pub username: String,
    pub password: String,
}

#[component]
pub fn LoginPage(cx: Scope, error: Option<String>) -> impl IntoView {
    let error_text = move || error.clone().unwrap_or_default();

    view! { cx,
        <div class="login-card">
            <h1>"ShellGuard Web Login"</h1>
            <form method="post" action="/login">
                <label for="username">"Username"</label>
                <input id="username" name="username" type="text" required />
                <label for="password">"Password"</label>
                <input id="password" name="password" type="password" required />
                <button type="submit">"Sign in"</button>
            </form>
            {move || {
                if !error_text().is_empty() {
                    view! { cx, <p class="error">{error_text()}</p> }
                } else {
                    view! { cx, <p></p> }
                }
            }}
        </div>
    }
}
