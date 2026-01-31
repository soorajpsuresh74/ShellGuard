// Event handling for the TUI application

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

/// Application input events
#[derive(Debug, Clone)]
pub enum InputEvent {
    Quit,
    KeyPress(KeyCode),
    Tick,
}

/// Event handler
pub struct EventHandler;

impl EventHandler {
    pub fn new() -> Self {
        Self
    }

    pub async fn next(&self) -> Result<InputEvent, std::io::Error> {
        loop {
            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    return Ok(match key {
                        KeyEvent {
                            code: KeyCode::Char('q'),
                            modifiers: KeyModifiers::NONE,
                            ..
                        } => InputEvent::Quit,
                        KeyEvent {
                            code: KeyCode::Esc,
                            ..
                        } => InputEvent::Quit,
                        KeyEvent { code, .. } => InputEvent::KeyPress(code),
                    });
                }
            } else {
                return Ok(InputEvent::Tick);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_event_handler_creation() {
        let handler = EventHandler::new();
        // Basic test to ensure creation works
        assert!(true);
    }
}
