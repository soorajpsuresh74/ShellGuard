use crate::configs::Config;
use crate::utils::api::ApiError;

#[path = "routes/private/mod.rs"]
pub mod private;
#[path = "routes/public/mod.rs"]
pub mod public;

pub enum ApiRoute {
    Login { username: String, password: String },
    Refresh { refresh_token: String },
}

pub fn dispatch(config: &Config, route: ApiRoute) -> Result<(String, String), ApiError> {
    match route {
        // --- Public Routes ---
        ApiRoute::Login { username, password } => {
            public::login::login_user(config, &username, &password)
        }
        ApiRoute::Refresh { refresh_token } => {
            public::refresh::refresh_token(config, &refresh_token)
        }

        // --- Private Routes (Future) ---
    }
}
