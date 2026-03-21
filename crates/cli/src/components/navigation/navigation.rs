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
    let pages = nav.get_pages();
    let items: Vec<ListItem> = pages
        .iter()
        .map(|&page| {
            // Create a line for each page, with a space for padding
            let line = Line::from(format!(" {}", page.to_string()));
            ListItem::new(line)
        })
        .collect();

    // Find the index of the current page to select it in the list
    let selected_index = pages
        .iter()
        .position(|&p| p == nav.current_page())
        .unwrap_or(0);

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Menu"))
        .highlight_style(
            Style::default()
                .bg(Color::Blue)
                .fg(Color::White)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol(">> ");

    // We use a `ListState` to programmatically select an item
    let mut state = ListState::default();
    state.select(Some(selected_index));

    // Render the list
    f.render_stateful_widget(list, area, &mut state);
}