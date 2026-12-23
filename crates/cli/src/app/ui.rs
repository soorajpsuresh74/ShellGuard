use crate::pages::login::Toast;

pub struct UiState {
    pub input: String,
    pub password: String,
    pub message: String,
    pub logo_frame: u32,
    pub toast: Option<Toast>,
}