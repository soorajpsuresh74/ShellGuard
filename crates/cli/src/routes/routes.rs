use crate::configs::Config;
use crate::utils::api::ApiError;
use crate::routes::public::LoginResponse;

#[path = "routes/private/mod.rs"]
pub mod private;
#[path = "routes/public/mod.rs"]
pub mod public;

pub enum ApiRoute {
    Login { username: String, password: String },
    Refresh { refresh_token: String },
    Logout { refresh_token: String },
}

pub enum ApiResponse {
    Login(LoginResponse),
    Refresh { access_token: String, refresh_token: String },
    Logout,
}

pub fn dispatch(config: &Config, route: ApiRoute) -> Result<ApiResponse, ApiError> {
    match route {
        // --- Public Routes ---
        ApiRoute::Login { username, password } => {
            public::login::login_user(config, &username, &password)
                .map(ApiResponse::Login)
        }
        ApiRoute::Refresh { refresh_token } => {
            public::refresh::refresh_token(config, &refresh_token)
                .map(|(access_token, refresh_token)| ApiResponse::Refresh { access_token, refresh_token })
        }
        ApiRoute::Logout { refresh_token } => {
            public::logout::logout_user(config, &refresh_token)
                .map(|_| ApiResponse::Logout)
        }
    }
}
