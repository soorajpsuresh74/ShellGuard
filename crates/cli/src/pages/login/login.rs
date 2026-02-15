use ratatui::{
    prelude::*,
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
};

use super::struct_def::{Login, InputMode};

pub fn draw_login_page(f: &mut Frame, app: &Login) {
    let area = centered_rect(60, 12, f.size());

    let main_block = Block::default()
        .title("Login")
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded);

    f.render_widget(main_block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(2)
        .constraints(
            [
                Constraint::Length(3), // Username
                Constraint::Length(3),
                Constraint::Min(1),
            ]
            .as_ref(),
        )
        .split(area);

    let (user_style, pass_style) = match app.input_mode {
        InputMode::Username => (Style::default().fg(Color::Yellow), Style::default()),
        InputMode::Password => (Style::default(), Style::default().fg(Color::Yellow)),
    };

    let username = Paragraph::new(app.username.as_str())
        .block(Block::default().borders(Borders::ALL).title("Username").border_style(user_style));
    
    let password_masked: String = app.password.chars().map(|_| '*').collect();
    let password = Paragraph::new(password_masked.as_str())
        .block(Block::default().borders(Borders::ALL).title("Password").border_style(pass_style));

    let message = Paragraph::new(app.message.as_str())
        .alignment(Alignment::Center);

    f.render_widget(username, chunks[0]);
    f.render_widget(password, chunks[1]);
    f.render_widget(message, chunks[2]);

    match app.input_mode {
        InputMode::Username => f.set_cursor(
            chunks[0].x + 1 + app.username.chars().count() as u16,
            chunks[0].y + 1,
        ),
        InputMode::Password => f.set_cursor(
            chunks[1].x + 1 + app.password.chars().count() as u16,
            chunks[1].y + 1,
        ),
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