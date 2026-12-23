use crate::{app::App, configs::Config};

#[derive(Debug)]
pub struct ApiError {
    pub status: u16,
    pub message: String,
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "API error (status {}): {}", self.status, self.message)
    }
}

impl std::error::Error for ApiError {}

pub fn get_config() -> Config {
    let config = Config::new();
    // println!("Loaded configuration: {:?}", config);
    config
}

pub fn get_api_url(config: &Config) -> String {
    format!("{}://{}:{}/api", config.protocol, config.host, config.port)
}

pub fn refresh_token(config: &Config, app: &mut App) -> Result<(), ApiError> {
    let refresh_token = match app.auth.refresh_token.as_ref() {
        Some(token) => token.clone(),
        None => return Err(ApiError { status: 0, message: "No refresh token available".to_string() }),
    };

    let response = crate::routes::dispatch(config, crate::routes::ApiRoute::Refresh { refresh_token })
        .map_err(|e| ApiError { status: e.status, message: e.message.clone() })?;

    match response {
        crate::routes::ApiResponse::Refresh { access_token, refresh_token } => {
            app.auth.access_token = Some(access_token);
            app.auth.refresh_token = Some(refresh_token);
            Ok(())
        }
        _ => Err(ApiError { status: 0, message: "Unexpected response type for refresh".to_string() }),
    }
}