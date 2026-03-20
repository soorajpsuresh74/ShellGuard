use crate::configs::Config;
use reqwest::blocking::Client;
use serde::Deserialize;

pub fn get_config() -> Config {
    let config = Config::new();
    // println!("Loaded configuration: {:?}", config);
    config
}

pub fn get_api_url(config: &Config) -> String {
    format!("{}://{}:{}/api", config.protocol, config.host, config.port)
}

pub fn login_user(config: &Config, username: &str, _password: &str) -> Result<String, String> {
    let url = get_api_url(config);
    // TODO: Implement actual HTTP request here using reqwest
    // For now, we simulate a successful login
    let endpoint = format!("{}/login", url);
    let client = Client::new();
    let response = client
        .post(&endpoint)
        .json(&serde_json::json!({
            "username": username,
            "password": _password
        }))
        .send()
        .map_err(|e| format!("Failed to send login request: {}", e))?;

    #[derive(Deserialize)]
    struct LoginResponse {
        message: String,
    }

    if response.status().is_success() {
        let body: LoginResponse = response
            .json()
            .map_err(|e| format!("Invalid response: {}", e))?;

        Ok(body.message)
    } else {
        let status = response.status();
        let text = response.text().unwrap_or("Unknown error".to_string());
        Err(format!("Error {}: {}", status, text))
    }
}
