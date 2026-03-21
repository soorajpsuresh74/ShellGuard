use ratatui::{
    prelude::*,
    widgets::{Block, BorderType, Borders, Paragraph},
};

use super::struct_def::{InputMode, Login, ToastLevel};
use crate::components::logo::logo::LOGO_FRAMES;
use ratatui::widgets::Clear;

pub fn draw_login_page(f: &mut Frame, app: &Login) {
    let area = centered_rect(60, 25, f.size());

    // Split the area into two parts: Logo (top) and Login Box (bottom)
    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(8), // Logo height
            Constraint::Length(1), // Gap
            Constraint::Min(10),   // Login Box height
        ])
        .split(area);

    // Smooth RGB transition using sine waves
    let t = app.logo_frame as f64 * 0.1;
    let r = (t.sin() * 127.0 + 128.0) as u8;
    let g = ((t + 2.0).sin() * 127.0 + 128.0) as u8;
    let b = ((t + 4.0).sin() * 127.0 + 128.0) as u8;
    let current_color = Color::Rgb(r, g, b);

    let logo_text = LOGO_FRAMES[app.logo_frame % LOGO_FRAMES.len()];

    let logo = Paragraph::new(logo_text)
        .alignment(Alignment::Center)
        .style(
            Style::default()
                .fg(current_color)
                .add_modifier(Modifier::BOLD),
        );
    f.render_widget(logo, main_layout[0]);

    // --- Login Box Section ---
    let login_area = main_layout[2];

    let main_block = Block::default()
        .title("Login")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded);
    f.render_widget(main_block, login_area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Username
            Constraint::Length(3), // Password
            Constraint::Length(1), // Gap
            Constraint::Length(3), // Button
            Constraint::Min(1),    // Message
        ])
        .split(login_area);

    let (user_style, pass_style, button_border_style) = match app.input_mode {
        InputMode::Username => (
            Style::default().fg(Color::Yellow),
            Style::default(),
            Style::default(),
        ),
        InputMode::Password => (
            Style::default(),
            Style::default().fg(Color::Yellow),
            Style::default(),
        ),
        InputMode::Button => (
            Style::default(),
            Style::default(),
            Style::default().fg(Color::Yellow),
        ),
    };

    let username = Paragraph::new(app.username.as_str()).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Username")
            .border_style(user_style),
    );

    let password_masked: String = app.password.chars().map(|_| '*').collect();
    let password = Paragraph::new(password_masked.as_str()).block(
        Block::default()
            .borders(Borders::ALL)
            .title("Password")
            .border_style(pass_style),
    );

    let button_widget = Paragraph::new(app.login_button.label.as_str())
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(button_border_style),
        );

    let button_area = centered_rect_horizontal(app.login_button.size.0, chunks[3]);

    let message = Paragraph::new(app.message.as_str())
        .style(Style::default().fg(Color::LightRed))
        .alignment(Alignment::Center);

    f.render_widget(username, chunks[0]);
    f.render_widget(password, chunks[1]);
    f.render_widget(button_widget, button_area);
    f.render_widget(message, chunks[4]);

    // --- Toast Notification ---
    if let Some(toast) = &app.toast {
        let max_width = f.size().width.saturating_sub(4);
        let width = ((toast.message.len() as u16) + 4).min(max_width);
        let height = 3;

        let toast_area = Rect::new(f.size().width.saturating_sub(width + 2), 1, width, height);

        let color = match toast.level {
            ToastLevel::Error => Color::Red,
            ToastLevel::Success => Color::Green,
            ToastLevel::Info => Color::Blue,
        };

        let block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(color));

        let p = Paragraph::new(toast.message.as_str())
            .block(block)
            .alignment(Alignment::Center);

        f.render_widget(Clear, toast_area); // Clear background behind toast
        f.render_widget(p, toast_area);
    }

    match app.input_mode {
        InputMode::Username => f.set_cursor(
            chunks[0].x + 1 + app.username.chars().count() as u16,
            chunks[0].y + 1,
        ),
        InputMode::Password => f.set_cursor(
            chunks[1].x + 1 + app.password.chars().count() as u16,
            chunks[1].y + 1,
        ),
        InputMode::Button => {} // No cursor when button is focused
    }
}

fn centered_rect(width: u16, height: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length((r.height.saturating_sub(height)) / 2),
            Constraint::Length(height),
            Constraint::Min(0),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length((r.width.saturating_sub(width)) / 2),
            Constraint::Length(width),
            Constraint::Min(0),
        ])
        .split(popup_layout[1])[1]
}

fn centered_rect_horizontal(width: u16, r: Rect) -> Rect {
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length((r.width.saturating_sub(width)) / 2),
            Constraint::Length(width),
            Constraint::Min(0),
        ])
        .split(r)[1]
}
