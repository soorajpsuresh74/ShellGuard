use std::io;
use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};

mod pages;

use pages::login::{Login, InputMode, draw_login_page, handle_input};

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
    };

    // 3. Main Loop
    loop {
        terminal.draw(|f| draw_login_page(f, &app))?;

        // handle_input returns true if Enter is pressed (exit condition)
        if handle_input(&mut app) {
            break;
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