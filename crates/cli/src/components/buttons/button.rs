#[derive(Clone, Debug, PartialEq)]
pub enum ButtonAction {
    Submit,
    Cancel,
    None,
}

pub struct Button {
    pub label: String,
    pub action: ButtonAction,
    pub color: String,
    pub size: (u16, u16),
    pub focused: bool,
}

impl Button {
    pub fn new(label: &str, action: ButtonAction) -> Self {
        Button {
            label: label.to_string(),
            action,
            color: "white".to_string(),
            size: (10, 3),
            focused: false,
        }
    }

    pub fn set_color(&mut self, color: &str) {
        self.color = color.to_string();
    }

    pub fn set_size(&mut self, width: u16, height: u16) {
        self.size = (width, height);
    }

    pub fn focus(&mut self) {
        self.focused = true;
    }

    pub fn blur(&mut self) {
        self.focused = false;
    }
}