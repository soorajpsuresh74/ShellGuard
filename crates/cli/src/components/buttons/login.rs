use super::button::{Button, ButtonAction};

pub fn login_button() -> Button {
    Button::new("Login", ButtonAction::Submit)
}