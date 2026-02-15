pub struct Login {
    pub username: String,
    pub password: String,
    pub input_mode: InputMode,
    pub message: String,
}

pub enum InputMode {
    Username,
    Password,
}