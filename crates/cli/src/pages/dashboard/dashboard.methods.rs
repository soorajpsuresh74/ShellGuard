use crossterm::event::{self, Event, KeyCode};
use super::struct_def::{Dashboard, DashboardAction};
use crate::components::navigation::Navigator;

pub fn handle_input(dashboard: &mut Dashboard) -> DashboardAction {
    if let Ok(true) = event::poll(std::time::Duration::from_millis(10)) {
        if let Ok(Event::Key(key)) = event::read() {
            match key.code {
                KeyCode::Char('q') | KeyCode::Esc => return DashboardAction::Exit,
                KeyCode::Down | KeyCode::Tab => dashboard.navigation.next_page(),
                KeyCode::Up | KeyCode::BackTab => dashboard.navigation.previous_page(),
                _ => {}
            }
        }
    }
    DashboardAction::None
}