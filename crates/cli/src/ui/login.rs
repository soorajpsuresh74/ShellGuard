// Login UI component

use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
    Frame,
};

/// Login screen state
#[derive(Debug, Clone, Default)]
pub struct LoginState {
    pub username: String,
    pub password: String,
    pub focused_field: FocusedField,
    pub error_message: Option<String>,
}

/// Which field is currently focused
#[derive(Debug, Clone, PartialEq)]
pub enum FocusedField {
    Username,
    Password,
}

impl Default for FocusedField {
    fn default() -> Self {
        FocusedField::Username
    }
}

impl LoginState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_field(&mut self) {
        self.focused_field = match self.focused_field {
            FocusedField::Username => FocusedField::Password,
            FocusedField::Password => FocusedField::Username,
        };
    }

    pub fn prev_field(&mut self) {
        self.next_field(); // Same as next for two fields
    }
}

/// Draw the login screen
pub fn draw_login(f: &mut Frame, area: Rect, state: &LoginState) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Title
            Constraint::Length(3), // Username
            Constraint::Length(3), // Password
            Constraint::Length(3), // Buttons
            Constraint::Min(0),    // Error message
        ])
        .split(area);

    // Title
    let title = Paragraph::new("ShellGuard Login")
        .style(Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(title, chunks[0]);

    // Username field
    let username_style = if state.focused_field == FocusedField::Username {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let username = Paragraph::new(format!("Username: {}", state.username))
        .style(username_style)
        .block(Block::default().borders(Borders::ALL).title("Username"));
    f.render_widget(username, chunks[1]);

    // Password field
    let password_style = if state.focused_field == FocusedField::Password {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let password_display = "*".repeat(state.password.len());
    let password = Paragraph::new(format!("Password: {}", password_display))
        .style(password_style)
        .block(Block::default().borders(Borders::ALL).title("Password"));
    f.render_widget(password, chunks[2]);

    // Buttons
    let buttons = Paragraph::new("[Login] [Cancel]")
        .alignment(Alignment::Center)
        .block(Block::default().borders(Borders::ALL));
    f.render_widget(buttons, chunks[3]);

    // Error message
    if let Some(error) = &state.error_message {
        let error_widget = Paragraph::new(error.as_str())
            .style(Style::default().fg(Color::Red))
            .wrap(Wrap { trim: true })
            .block(Block::default().borders(Borders::ALL).title("Error"));
        f.render_widget(error_widget, chunks[4]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_login_state_creation() {
        let state = LoginState::new();
        assert_eq!(state.username, "");
        assert_eq!(state.password, "");
        assert_eq!(state.focused_field, FocusedField::Username);
    }

    #[test]
    fn test_field_navigation() {
        let mut state = LoginState::new();
        assert_eq!(state.focused_field, FocusedField::Username);
        state.next_field();
        assert_eq!(state.focused_field, FocusedField::Password);
        state.next_field();
        assert_eq!(state.focused_field, FocusedField::Username);
    }
}
