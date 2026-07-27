pub mod detail;
pub mod header;
pub mod help;
pub mod media_list;
pub mod search;

use crate::app::{App, Modal};
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Style},
    widgets::Paragraph,
    Frame,
};

pub fn render(f: &mut Frame, app: &mut App) {
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(5), // Header & Tabs
            Constraint::Length(3), // Search bar
            Constraint::Min(10),   // Main Catalog & Preview Panel
            Constraint::Length(1), // Footer status bar
        ])
        .split(f.area());

    header::render_header(f, main_chunks[0], app);
    search::render_search_bar(f, main_chunks[1], app);
    media_list::render_media_list(f, main_chunks[2], app);

    // Status bar
    let status_text = app
        .status_message
        .as_deref()
        .unwrap_or("Press '?' for help | '/' to search | 'q' to quit");

    let status_bar = Paragraph::new(format!(" {}", status_text))
        .style(Style::default().bg(Color::Rgb(20, 20, 30)).fg(Color::Yellow));
    f.render_widget(status_bar, main_chunks[3]);

    // Modals
    match &app.modal {
        Modal::Help => help::render_help_modal(f, f.area()),
        Modal::Detail
        | Modal::SeasonSelect { .. }
        | Modal::EpisodeSelect { .. }
        | Modal::ServerSelect { .. } => detail::render_detail_modal(f, f.area(), app),
        Modal::None => {}
    }
}
