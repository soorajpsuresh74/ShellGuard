use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers, KeyEventKind};
use super::struct_def::{Login, InputMode};


pub fn handle_input(app: &mut Login) -> bool {
    let event = event::read().unwrap();
    match event {
        Event::Key(key) => {
            if key.kind != KeyEventKind::Press {
                return false;
            }
            match key.code {
                KeyCode::Esc => return true,
                KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return true,
                KeyCode::Tab => {
                    app.input_mode = match app.input_mode {
                        InputMode::Username => InputMode::Password,
                        InputMode::Password => InputMode::Username,
                    };
                }
                KeyCode::BackTab => {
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
                            return true;
                        }
                    }
                },
                KeyCode::Backspace => {
                    app.message.clear();
                    match app.input_mode {
                        InputMode::Username => { app.username.pop(); },
                        InputMode::Password => { app.password.pop(); },
                    }
                }
                KeyCode::Char(c) => {
                    app.message.clear();
                    match app.input_mode {
                        InputMode::Username => { app.username.push(c); },
                        InputMode::Password => { app.password.push(c); },
                    }
                }
                _ => {}
            }
        },
        Event::Resize(_, _) => {}, // Explicitly handle resize to trigger redraw
        _ => {}
    }
    false
}