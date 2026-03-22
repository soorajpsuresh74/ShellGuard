use ratatui::{
    prelude::*,
    widgets::{Block, Borders, List, ListItem, ListState},
};

use super::struct_def::{Navigation, Navigator, Page};

// Helper to convert Page enum to a display string.
// This could also be derived using a crate like `strum`, but a simple impl is fine.
impl std::fmt::Display for Page {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self)
    }
}

/// Renders the navigation menu as a stateful list.
/// The currently active page is highlighted.
pub fn draw_navigation_menu(f: &mut Frame, area: Rect, nav: &Navigation) {
    let all_pages = nav.get_pages();
    // Split pages into main menu and user menu (bottom)
    let (bottom_pages, top_pages): (Vec<Page>, Vec<Page>) = all_pages
        .iter()
        .cloned()
        .partition(|&p| p == Page::Account || p == Page::Logout);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Min(0),
            Constraint::Length(4), // Account + Logout + Borders
        ])
        .split(area);

    // Render Top List
    let top_items: Vec<ListItem> = top_pages
        .iter()
        .map(|&page| ListItem::new(Line::from(format!(" {}", page))))
        .collect();

    let top_list = List::new(top_items)
        .block(Block::default().borders(Borders::ALL).title("Menu"))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    let mut top_state = ListState::default();
    if let Some(idx) = top_pages.iter().position(|&p| p == nav.current_page()) {
        top_state.select(Some(idx));
    }
    f.render_stateful_widget(top_list, chunks[0], &mut top_state);

    // Render Bottom List (User)
    let bottom_items: Vec<ListItem> = bottom_pages
        .iter()
        .map(|&page| ListItem::new(Line::from(format!(" {}", page))))
        .collect();

    let bottom_list = List::new(bottom_items)
        .block(Block::default().borders(Borders::ALL).title("User"))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    let mut bottom_state = ListState::default();
    if let Some(idx) = bottom_pages.iter().position(|&p| p == nav.current_page()) {
        bottom_state.select(Some(idx));
    }
    f.render_stateful_widget(bottom_list, chunks[1], &mut bottom_state);
}