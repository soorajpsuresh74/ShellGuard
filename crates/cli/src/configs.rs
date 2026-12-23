
use std::env;

#[derive(Debug)]
pub struct Config {
    pub port: u16,
    pub host: String,
    pub protocol: String,
    pub app_name: String,
}

impl Config {
    pub fn new() -> Self {
        let port = env::var("port").unwrap_or("8080".into()).parse().unwrap_or(8080);
        let host = env::var("host").unwrap_or("localhost".into());
        let protocol = env::var("protocol").unwrap_or("http".into());
        let app_name = env::var("AppName").unwrap_or("ShellGuard".into());

        Config {
            port,
            host,
            protocol,
            app_name,
        }
    }
}