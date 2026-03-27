use crossterm::event::{self, Event, KeyCode, MouseButton, MouseEventKind};
use crossterm::terminal::size;
use std::time::Duration;
use super::struct_def::{Dashboard, DashboardAction};
use crate::components::navigation::{Navigator, Page};

pub fn handle_input(dashboard: &mut Dashboard) -> DashboardAction {
    if let Ok(true) = event::poll(Duration::from_millis(10)) {
        if let Ok(event) = event::read() {
            match event {
                Event::Key(key) => match key.code {
                    KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => dashboard.navigation.next_page(),
                    KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => dashboard.navigation.previous_page(),
                    KeyCode::Enter => {
                        if dashboard.navigation.current_page() == Page::Logout {
                            return DashboardAction::Logout;
                        }
                    }
                    KeyCode::Char('q') | KeyCode::Esc => return DashboardAction::Exit,
                    _ => {}
                },
                Event::Mouse(mouse) => {
                    if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
                        let x = mouse.column;
                        let y = mouse.row;
                        if x < 25 && y > 0 {
                            if let Ok((_, height)) = size() {
                                let bottom_height = 4;
                                let top_height = height.saturating_sub(bottom_height);
                                let pages = dashboard.navigation.get_pages();
                                let (bottom_pages, top_pages): (Vec<Page>, Vec<Page>) = pages
                                    .iter()
                                    .cloned()
                                    .partition(|&p| p == Page::Account || p == Page::Logout);

                                if y < top_height - 1 {
                                    let index = (y - 1) as usize;
                                    if index < top_pages.len() {
                                        dashboard.navigation.go_to_page(top_pages[index]);
                                    }
                                } else if y >= top_height + 1 {
                                    let rel_y = y.saturating_sub(top_height);
                                    let index = (rel_y - 1) as usize;
                                    if index < bottom_pages.len() {
                                        dashboard.navigation.go_to_page(bottom_pages[index]);
                                        if bottom_pages[index] == Page::Logout {
                                            return DashboardAction::Logout;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    DashboardAction::None
}