use crate::components::buttons::button::Button;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ToastLevel {
    Info,
    Success,
    Error,
}

pub struct Toast {
    pub message: String,
    pub level: ToastLevel,
    pub start_time: Instant,
    pub duration: Duration,
}

impl Toast {
    pub fn new(message: &str, level: ToastLevel) -> Self {
        Self {
            message: message.to_string(),
            level,
            start_time: Instant::now(),
            duration: Duration::from_secs(3),
        }
    }
}

pub struct Login {
    pub username: String,
    pub password: String,
    pub input_mode: InputMode,
    pub toast: Option<Toast>,
    pub message: String,
    pub logo_frame: usize,
    pub login_button: Button,
}

pub enum InputMode {
    Username,
    Password,
    Button,
}

pub enum LoginAction {
    None,
    Submit,
    Exit,
}