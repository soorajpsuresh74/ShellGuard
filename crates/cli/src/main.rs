use std::io;
use std::time::{Duration, Instant};
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

mod pages;
mod components;
mod utils;
mod configs;

use crate::components::buttons::login::login_button;
use pages::login::{Login, InputMode, LoginAction, draw_login_page, handle_input};
use utils::api;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Setup Terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // 2. Initialize App State
    let mut app = Login {
        username: String::new(),
        password: String::new(),
        input_mode: InputMode::Username,
        message: String::new(),
        logo_frame: 0,
        login_button: login_button(),
    };

    let mut last_tick = Instant::now();
    // 3. Main Loop
    loop {
        terminal.draw(|f| draw_login_page(f, &app))?;

        if last_tick.elapsed() >= Duration::from_millis(400) {
            app.logo_frame = app.logo_frame.wrapping_add(1);
            last_tick = Instant::now();
        }

        // handle_input returns true if Enter is pressed (exit condition)
        match handle_input(&mut app) {
            LoginAction::Exit => break,
            LoginAction::Submit => {
                let config = api::get_config();
                match api::login_user(&config, &app.username, &app.password) {
                    Ok(msg) => {
                        app.message = msg;
                        // TODO: Transition to dashboard or next screen here
                        // app.screen = Screen::Dashboard;
                    }
                    Err(err) => app.message = err,
                }
            }
            LoginAction::None => {}
        }
    }

    // 4. Restore Terminal
    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;

    Ok(())
}