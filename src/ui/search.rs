use crate::app::{App, InputMode};
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Frame,
};

pub fn render_search_bar(f: &mut Frame, area: Rect, app: &App) {
    let (border_color, title) = match app.input_mode {
        InputMode::Search => (Color::Yellow, " 🔍 Search (Press Enter to submit, Esc to cancel) "),
        InputMode::Normal => (Color::DarkGray, " 🔍 Search (Press '/' or 's' to type) "),
    };

    let content = if app.input_mode == InputMode::Search {
        Line::from(vec![
            Span::styled("Query: ", Style::default().fg(Color::Yellow)),
            Span::styled(&app.search_query, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            Span::styled("█", Style::default().fg(Color::Yellow)),
        ])
    } else if !app.search_query.is_empty() {
        Line::from(vec![
            Span::styled("Active Search: ", Style::default().fg(Color::Cyan)),
            Span::styled(&app.search_query, Style::default().fg(Color::White)),
            Span::styled(" (Press Esc to clear)", Style::default().fg(Color::DarkGray)),
        ])
    } else {
        Line::from(Span::styled(
            "Search movies, TV shows, anime, or channels...",
            Style::default().fg(Color::DarkGray),
        ))
    };

    let paragraph = Paragraph::new(content).block(
        Block::default()
            .borders(Borders::ALL)
            .title(title)
            .border_style(Style::default().fg(border_color)),
    );

    f.render_widget(paragraph, area);
}
