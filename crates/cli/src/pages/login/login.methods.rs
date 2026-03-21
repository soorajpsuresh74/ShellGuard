use crossterm::event::{
    self, Event, KeyCode, KeyModifiers, KeyEventKind, MouseEventKind, MouseButton
};
use crossterm::terminal::size;
use std::time::Duration;
use super::struct_def::{Login, InputMode, LoginAction, Toast, ToastLevel};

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

                KeyCode::Tab => {
                    app.input_mode = match app.input_mode {
                        InputMode::Username => InputMode::Password,
                        InputMode::Password => InputMode::Button,
                        InputMode::Button => InputMode::Username,
                    };
                }

                KeyCode::BackTab => {
                    app.input_mode = match app.input_mode {
                        InputMode::Username => InputMode::Button,
                        InputMode::Password => InputMode::Username,
                        InputMode::Button => InputMode::Password,
                    };
                }

                KeyCode::Enter => match app.input_mode {
                    InputMode::Username => app.input_mode = InputMode::Password,
                    InputMode::Password => app.input_mode = InputMode::Button,
                    InputMode::Button => {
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
                        InputMode::Button => {}
                    }
                }

                KeyCode::Char(c) => {
                    app.message.clear();
                    match app.input_mode {
                        InputMode::Username => app.username.push(c),
                        InputMode::Password => app.password.push(c),
                        InputMode::Button => {}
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
                    let password_y_start = username_y_start + 3; // Username is 3 high
                    let button_y_start = password_y_start + 3 + 1; // Password(3) + Gap(1)
                    let input_width = area_width - 2; // Margin(1) on both sides

                    if x >= area_x + 1 && x < area_x + 1 + input_width {
                        if y >= username_y_start && y < username_y_start + 3 {
                            app.input_mode = InputMode::Username;
                        } else if y >= password_y_start && y < password_y_start + 3 {
                            app.input_mode = InputMode::Password;
                        }
                    }

                    let button_width = app.login_button.size.0;
                    let button_x_start = area_x + 1 + (input_width.saturating_sub(button_width)) / 2;

                    if x >= button_x_start && x < button_x_start + button_width && y >= button_y_start && y < button_y_start + 3 {
                        app.input_mode = InputMode::Button;
                        // Submit on click
                        if app.username.trim().is_empty() || app.password.trim().is_empty() {
                            app.message = "Username and Password are required!".to_string();
                        } else {
                            return LoginAction::Submit;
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