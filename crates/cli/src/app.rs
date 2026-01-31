//! Application State Management
//!
//! Manages the TUI application state and screen transitions.

use std::fmt;
use shellguard_common::models::{TokenResponse, User};

use crate::ui::SubScreen;
use crate::ui::login::LoginState;

/// Available screens in the TUI
#[derive(Debug, Clone, PartialEq)]
pub enum Screen {
    Login,
    Dashboard,
    Users,
    Settings,
    Logout,
}

/// Application state
#[derive(Debug)]
pub struct AppState {
    /// Current active screen
    pub current_screen: Screen,
    /// Current sub-screen (for dashboard)
    pub current_sub_screen: SubScreen,
    /// User authentication state
    pub auth_token: Option<String>,
    /// Current user info
    pub current_user: Option<User>,
    /// API base URL
    pub api_url: String,
    /// Error message to display
    pub error_message: Option<String>,
    /// Success message to display
    pub success_message: Option<String>,
    /// Loading state
    pub is_loading: bool,
    /// Login form state
    pub login_state: LoginState,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            current_screen: Screen::Login,
            current_sub_screen: SubScreen::Overview,
            auth_token: None,
            current_user: None,
            api_url: std::env::var("API_URL").unwrap_or_else(|_| "http://localhost:8080".to_string()),
            error_message: None,
            success_message: None,
            is_loading: false,
            login_state: LoginState::default(),
        }
    }
}

impl AppState {
    /// Create a new application state
    pub fn new() -> Self {
        Self::default()
    }

    /// Set the authentication token
    pub fn set_auth(&mut self, token: TokenResponse, user: User) {
        self.auth_token = Some(token.access_token);
        self.current_user = Some(user);
        self.current_screen = Screen::Dashboard;
        self.error_message = None;
    }

    /// Clear authentication
    pub fn clear_auth(&mut self) {
        self.auth_token = None;
        self.current_user = None;
        self.current_screen = Screen::Login;
    }

    /// Check if user is authenticated
    pub fn is_authenticated(&self) -> bool {
        self.auth_token.is_some()
    }

    /// Set error message
    pub fn set_error(&mut self, message: String) {
        self.error_message = Some(message);
        self.is_loading = false;
    }

    /// Clear error message
    pub fn clear_error(&mut self) {
        self.error_message = None;
    }

    /// Set success message
    pub fn set_success(&mut self, message: String) {
        self.success_message = Some(message);
    }

    /// Clear success message
    pub fn clear_success(&mut self) {
        self.success_message = None;
    }

    /// Set loading state
    pub fn set_loading(&mut self, loading: bool) {
        self.is_loading = loading;
    }

    /// Navigate to a screen
    pub fn navigate_to(&mut self, screen: Screen) {
        self.current_screen = screen;
    }

    /// Get the API URL with a path
    pub fn api_url_with(&self, path: &str) -> String {
        format!("{}{}", self.api_url, path)
    }
}

/// Events that can be sent to the application
#[derive(Debug)]
pub enum AppEvent {
    /// Authentication successful
    AuthSuccess(TokenResponse, User),
    /// Authentication failed
    AuthFailed(String),
    /// Data loaded successfully
    DataLoaded,
    /// Error occurred
    Error(String),
    /// Quit application
    Quit,
}

impl fmt::Display for AppEvent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppEvent::AuthSuccess(_, _) => write!(f, "Authentication successful"),
            AppEvent::AuthFailed(msg) => write!(f, "Authentication failed: {}", msg),
            AppEvent::DataLoaded => write!(f, "Data loaded"),
            AppEvent::Error(msg) => write!(f, "Error: {}", msg),
            AppEvent::Quit => write!(f, "Quitting"),
        }
    }
}
