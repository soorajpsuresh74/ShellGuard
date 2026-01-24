use ratatui::{
    backend::CrosstermBackend,
    Terminal,
    widgets::{Block, Borders},
};
use crossterm::event::{self, Event, KeyCode};
use std::io;

pub fn run_tui() -> io::Result<()> {
    let stdout = io::stdout();
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    loop {
        terminal.draw(|f| {
            let area = f.area();
            let block = Block::default()
                .title("ShellGuard TUI")
                .borders(Borders::ALL);
            f.render_widget(block, area);
        })?;

        if let Event::Key(key) = event::read()? {
            if key.code == KeyCode::Char('q') {
                break; // Press 'q' to exit
            }
        }
    }

    Ok(())
}

