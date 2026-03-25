use crate::configs::Config;
use crate::utils::api::ApiError;

#[path = "routes/private/mod.rs"]
pub mod private;
#[path = "routes/public/mod.rs"]
pub mod public;

pub enum ApiRoute {
    Login { username: String, password: String },
}

pub fn dispatch(config: &Config, route: ApiRoute) -> Result<(String, String), ApiError> {
    match route {
        // --- Public Routes ---
        ApiRoute::Login { username, password } => {
            public::login::login_user(config, &username, &password)
        }

        // --- Private Routes (Future) ---
    }
}
