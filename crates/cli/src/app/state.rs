use super::{AuthState, Screen, UiState};
use crate::pages::dashboard::Dashboard;
use crate::pages::login::Login;
use crate::utils::logger::Logger;

pub struct App {
    pub screen: Screen,
    pub auth: AuthState,
    pub ui: UiState,
    pub logger: Logger,
    pub login: Login,
    pub dashboard: Dashboard,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::Login,
            auth: AuthState {
                access_token: None,
                refresh_token: None,
                user: None,
                expires_in: None,
                tenant: None,
            },
            ui: UiState {
                input: String::new(),
                password: String::new(),
                message: String::new(),
                logo_frame: 0,
                toast: None,
            },
            logger: Logger::new(),
            login: Login::default(),
            dashboard: Dashboard::new(),
        }
    }
}
