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
mod app;

use crate::app::{App, Screen};
use crate::utils::api;
use pages::login::{
    Login, LoginAction, Toast, ToastLevel, draw_login_page, handle_input,
};
use pages::dashboard::{
    DashboardAction, draw_dashboard_page, handle_input as handle_dashboard_input,
};

use crate::utils::expiry::calculate_expiry;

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

    // 2. Initialize App State
    let mut app = App::new();
    app.logger.log("App started");

    let config = api::get_config();
    let mut last_tick = Instant::now();

    // 3. Main Loop
    loop {
        let action = match app.screen {
            Screen::Login => {
                terminal.draw(|f| draw_login_page(f, &app.login))?;

                // Animation logic
                if last_tick.elapsed() >= Duration::from_millis(400) {
                    app.login.logo_frame = app.login.logo_frame.wrapping_add(1);
                    last_tick = Instant::now();
                }

                // Toast expiration
                if let Some(toast) = &app.login.toast {
                    if toast.start_time.elapsed() >= toast.duration {
                        app.login.toast = None;
                    }
                }

                // Handle Login Input
                match handle_input(&mut app.login) {
                    LoginAction::Exit => AppAction::Exit,
                    LoginAction::Submit => {
                        let config = api::get_config();
                        let route = routes::ApiRoute::Login {
                            username: app.login.username.clone(),
                            password: app.login.password.clone(),
                        };
                        match routes::dispatch(&config, route) {
                            Ok(routes::ApiResponse::Login(login_response)) => {
                                app.logger.log(&format!("Login success for user: {}", app.login.username));
                                app.logger.log(&format!("Received Access Token: {}", login_response.access_token));
                                app.logger.log(&format!("Received Refresh Token: {}", login_response.refresh_token));
                                let expires_in = calculate_expiry(&login_response);
                                app.auth.access_token = Some(login_response.access_token.clone());
                                app.auth.refresh_token = Some(login_response.refresh_token.clone());
                                app.auth.user = Some(login_response.user);
                                app.auth.tenant = Some(login_response.tenant.clone());
                                app.auth.expires_in = Some(expires_in);
                                app.dashboard.tenant = Some(login_response.tenant);
                                app.screen = Screen::Dashboard;
                                AppAction::SwitchToDashboard
                            }
                            Ok(routes::ApiResponse::Refresh { access_token, refresh_token }) => {
                                // This path should not happen during login flow, but handle gracefully.
                                app.logger.log("Received refresh response on login flow");
                                app.auth.access_token = Some(access_token);
                                app.auth.refresh_token = Some(refresh_token);
                                app.screen = Screen::Dashboard;
                                AppAction::SwitchToDashboard
                            }
                            Ok(routes::ApiResponse::Logout) => {
                                app.logger.log("Unexpected logout response during login flow");
                                AppAction::None
                            }
                            Err(err) => {
                                app.logger.log(&format!("Login fail: {}", err.message));
                                let custom_msg = match err.status {
                                    401 => "Invalid username or password",
                                    404 => "User not found",
                                    500 => "Server error, try again later",
                                    0 => "Network error",
                                    _ => "Something went wrong",
                                };
                                app.login.toast = Some(Toast::new(err.message.as_str(), ToastLevel::Error));
                                app.login.message = custom_msg.to_string();
                                AppAction::None
                            }
                        }
                    }
                    LoginAction::None => AppAction::None,
                }
            }
            Screen::Dashboard => {
                terminal.draw(|f| draw_dashboard_page(f, &app.dashboard))?;
                match handle_dashboard_input(&mut app.dashboard) {
                    DashboardAction::Exit => {
                        app.logger.log("Dashboard exit triggered");
                        AppAction::Exit
                    }
                    DashboardAction::None => AppAction::None,
                    DashboardAction::Logout => {
                        if let Some(refresh_token) = app.auth.refresh_token.clone() {
                            let route = routes::ApiRoute::Logout { refresh_token };
                            match routes::dispatch(&config, route) {
                                Ok(routes::ApiResponse::Logout) => {
                                    app.logger.log("Logout API call successful");
                                }
                                Ok(_) => {
                                    app.logger.log("Logout API call returned unexpected response");
                                }
                                Err(err) => { app.logger.log(&format!("Logout API call failed: {}", err.message)); }
                            }
                        } else {
                            app.logger.log("No refresh token available for logout API call");
                        }

                        app.logger.log("Logout triggered");
                        app.auth.logout();
                        app.dashboard.tenant = None;
                        app.login = Login::default();
                        app.screen = Screen::Login;
                        AppAction::None
                    }
                }
            }
        };

        // Apply state transitions
        match action {
            AppAction::Exit => break,
            AppAction::SwitchToDashboard => app.screen = Screen::Dashboard,
            AppAction::None => {}
        }
    }

    app.logger.log("App is shutting down");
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
