// UI module declarations

pub mod login;

pub use login::{draw_login, LoginState, FocusedField};

/// Sub-screens for the dashboard
#[derive(Debug, Clone, PartialEq)]
pub enum SubScreen {
    Overview,
    Users,
    Roles,
    Settings,
}
