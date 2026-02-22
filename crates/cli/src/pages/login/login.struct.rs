pub struct Login {
    pub username: String,
    pub password: String,
    pub input_mode: InputMode,
    pub message: String,
    pub logo_frame: usize,
}

pub enum InputMode {
    Username,
    Password,
}

pub enum LoginAction {
    None,
    Submit,
    Exit,
}