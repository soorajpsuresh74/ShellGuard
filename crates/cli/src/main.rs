use std::io;
use crossterm::{
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use shellguard_cli::app::{AppState, AppEvent};
use shellguard_cli::event::{EventHandler, InputEvent};
use shellguard_cli::ui;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app state
    let mut app_state = AppState::new();

    // Create event handler
    let event_handler = EventHandler::new();

    // Main application loop
    loop {
        // Draw the current screen
        terminal.draw(|f| {
            match app_state.current_screen {
                shellguard_cli::app::Screen::Login => {
                    ui::draw_login(f, f.size(), &app_state.login_state);
                }
                _ => {
                    // TODO: Implement other screens
                    let block = ratatui::widgets::Block::default()
                        .title("ShellGuard TUI")
                        .borders(ratatui::widgets::Borders::ALL);
                    f.render_widget(block, f.size());
                }
            }
        })?;

        // Handle events
        match event_handler.next().await? {
            InputEvent::Quit => break,
            InputEvent::KeyPress(key) => {
                // TODO: Handle key presses for login form
                match key {
                    crossterm::event::KeyCode::Esc => break,
                    _ => {}
                }
            }
            InputEvent::Tick => {}
        }
    }

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_main_placeholder() {
        // Placeholder test for main function
        assert!(true);
    }
}
