use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::io;
use std::time::{Duration, Instant};

mod components;
mod configs;
mod pages;
#[path = "routes/routes.rs"]
mod routes;
mod utils;

use crate::components::buttons::login::login_button;
use pages::login::{
    InputMode, Login, LoginAction, Toast, ToastLevel, draw_login_page, handle_input,
};
use pages::dashboard::{
    Dashboard, DashboardAction, draw_dashboard_page, handle_input as handle_dashboard_input,
};
use utils::api;

enum AppState {
    Login(Login),
    Dashboard(Dashboard),
}

enum AppAction {
    None,
    Exit,
    SwitchToDashboard,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Setup Terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // 2. Initialize App State (Start with Login)
    let mut app_state = AppState::Login(Login {
        username: String::new(),
        password: String::new(),
        input_mode: InputMode::Username,
        toast: None,
        message: String::new(),
        logo_frame: 0,
        login_button: login_button(),
    });

    let mut last_tick = Instant::now();

    // 3. Main Loop
    loop {
        let action = match &mut app_state {
            AppState::Login(app) => {
                terminal.draw(|f| draw_login_page(f, app))?;

                // Animation logic
                if last_tick.elapsed() >= Duration::from_millis(400) {
                    app.logo_frame = app.logo_frame.wrapping_add(1);
                    last_tick = Instant::now();
                }

                // Toast expiration
                if let Some(toast) = &app.toast {
                    if toast.start_time.elapsed() >= toast.duration {
                        app.toast = None;
                    }
                }

                // Handle Login Input
                match handle_input(app) {
                    LoginAction::Exit => AppAction::Exit,
                    LoginAction::Submit => {
                        let config = api::get_config();
                        let route = routes::ApiRoute::Login {
                            username: app.username.clone(),
                            password: app.password.clone(),
                        };
                        match routes::dispatch(&config, route) {
                            Ok(_) => AppAction::SwitchToDashboard,
                            Err(err) => {
                                let custom_msg = match err.status {
                                    401 => "Invalid username or password",
                                    404 => "User not found",
                                    500 => "Server error, try again later",
                                    0 => "Network error",
                                    _ => "Something went wrong",
                                };
                                app.toast = Some(Toast::new(err.message.as_str(), ToastLevel::Error));
                                app.message = custom_msg.to_string();
                                AppAction::None
                            }
                        }
                    }
                    LoginAction::None => AppAction::None,
                }
            }
            AppState::Dashboard(dashboard) => {
                terminal.draw(|f| draw_dashboard_page(f, dashboard))?;
                // Handle Dashboard Input
                match handle_dashboard_input(dashboard) {
                    DashboardAction::Exit => AppAction::Exit,
                    DashboardAction::None => AppAction::None,
                }
            }
        };

        // Apply state transition
        match action {
            AppAction::Exit => break,
            AppAction::SwitchToDashboard => {
                // Initialize dashboard state
                app_state = AppState::Dashboard(Dashboard::new());
            }
            AppAction::None => {}
        }
    }

    // 4. Restore Terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}
