use crate::configs::Config;

pub fn get_config() -> Config {
    let config = Config::new();
    println!("Loaded configuration: {:?}", config);
    config
}

pub fn get_api_url(config: &Config) -> String {
    format!("{}://{}:{}/api", config.protocol, config.host, config.port)
}

pub fn login_user(config: &Config, username: &str, _password: &str) -> Result<String, String> {
    let url = get_api_url(config);
    // TODO: Implement actual HTTP request here using reqwest
    // For now, we simulate a successful login
    Ok(format!("Simulated login to {} for user {}", url, username))
}