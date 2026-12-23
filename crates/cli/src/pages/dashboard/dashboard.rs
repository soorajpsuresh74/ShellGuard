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

    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5),
            Constraint::Min(0),
        ])
        .split(chunks[1]);

    let tenant_display = dashboard
        .tenant
        .clone()
        .unwrap_or_else(|| "No tenant assigned".to_string());

    let tenant_info = Paragraph::new(format!("Tenant: {}", tenant_display))
        .block(Block::default().borders(Borders::ALL).title("Tenant"))
        .alignment(Alignment::Left);

    f.render_widget(tenant_info, main_chunks[0]);

    let page_title = format!("{:?}", dashboard.navigation.current_page());
    let content = Paragraph::new(format!("Content for {}", page_title))
        .block(Block::default().borders(Borders::ALL).title(page_title.as_str()))
        .alignment(Alignment::Center);

    f.render_widget(content, main_chunks[1]);
}