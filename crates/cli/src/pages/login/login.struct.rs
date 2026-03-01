use crate::components::buttons::button::Button;

pub struct Login {
    pub username: String,
    pub password: String,
    pub input_mode: InputMode,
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