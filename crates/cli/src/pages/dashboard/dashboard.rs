use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::components::navigation::{Navigator, draw_navigation_menu};
use super::struct_def::Dashboard;

pub fn draw_dashboard_page(f: &mut Frame, dashboard: &Dashboard) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(25), // Navigation Sidebar width
            Constraint::Min(0),     // Main Content
        ])
        .split(f.size());

    // 1. Draw Navigation Sidebar
    draw_navigation_menu(f, chunks[0], &dashboard.navigation);

    // 2. Draw Content Area (Placeholder for now)
    let page_title = format!("{:?}", dashboard.navigation.current_page());
    let content = Paragraph::new(format!("Content for {}", page_title))
        .block(Block::default().borders(Borders::ALL).title(page_title.as_str()))
        .alignment(Alignment::Center);

    f.render_widget(content, chunks[1]);
}

// Removed old embedded input handler from dashboard view. Input is handled in dashboard.methods.rs via pages::dashboard::handle_input.