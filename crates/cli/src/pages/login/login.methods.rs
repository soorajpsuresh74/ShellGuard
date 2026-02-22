use crossterm::event::{
    self, Event, KeyCode, KeyModifiers, KeyEventKind, MouseEventKind, MouseButton
};
use crossterm::terminal::size;
use std::time::Duration;
use super::struct_def::{Login, InputMode, LoginAction};

pub fn handle_input(app: &mut Login) -> LoginAction {
    // Check if an event is available within 10ms to allow the animation loop to run.
    if !event::poll(Duration::from_millis(10)).unwrap() {
        return LoginAction::None;
    }

    let event = event::read().unwrap();

    match event {
        // ---------- KEYBOARD ----------
        Event::Key(key) => {
            if key.kind != KeyEventKind::Press {
                return LoginAction::None;
            }

            match key.code {
                KeyCode::Esc => return LoginAction::Exit,

                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return LoginAction::Exit,

                KeyCode::Tab | KeyCode::BackTab => {
                    app.input_mode = match app.input_mode {
                        InputMode::Username => InputMode::Password,
                        InputMode::Password => InputMode::Username,
                    };
                }

                KeyCode::Enter => match app.input_mode {
                    InputMode::Username => app.input_mode = InputMode::Password,
                    InputMode::Password => {
                        if app.username.trim().is_empty() || app.password.trim().is_empty() {
                            app.message = "Username and Password are required!".to_string();
                        } else {
                            return LoginAction::Submit;
                        }
                    }
                },

                KeyCode::Backspace => {
                    app.message.clear();
                    match app.input_mode {
                        InputMode::Username => { app.username.pop(); }
                        InputMode::Password => { app.password.pop(); }
                    }
                }

                KeyCode::Char(c) => {
                    app.message.clear();
                    match app.input_mode {
                        InputMode::Username => app.username.push(c),
                        InputMode::Password => app.password.push(c),
                    }
                }

                _ => {}
            }
        }

        // ---------- MOUSE ----------
        Event::Mouse(mouse) => {
            if let MouseEventKind::Down(MouseButton::Left) = mouse.kind {
                let x = mouse.column;
                let y = mouse.row;
                
                // Calculate dynamic layout coordinates to match draw_login_page
                if let Ok((term_width, term_height)) = size() {
                    let area_width = 60;
                    let area_height = 25;
                    
                    let area_x = (term_width.saturating_sub(area_width)) / 2;
                    let area_y = (term_height.saturating_sub(area_height)) / 2;

                    // Offsets based on Layout in login.rs:
                    // Logo(8) + Gap(1) + Margin(1) = 10
                    let username_y_start = area_y + 10;
                    let password_y_start = area_y + 13; // Username is 3 high
                    let input_width = area_width - 2; // Margin(1) on both sides

                    if x >= area_x + 1 && x < area_x + 1 + input_width {
                        if y >= username_y_start && y < username_y_start + 3 {
                            app.input_mode = InputMode::Username;
                        } else if y >= password_y_start && y < password_y_start + 3 {
                            app.input_mode = InputMode::Password;
                        }
                    }
                }
            }
        }

        Event::Resize(_, _) => {}

        _ => {}
    }

    LoginAction::None
}