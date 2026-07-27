use crate::ui::detail::centered_rect;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, Paragraph},
    Frame,
};

pub fn render_help_modal(f: &mut Frame, area: Rect) {
    let popup_area = centered_rect(75, 75, area);
    f.render_widget(Clear, popup_area);

    let help_text = vec![
        Line::from(Span::styled("SageMovies TUI - Keybindings & Controls", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD))),
        Line::from(""),
        Line::from(vec![
            Span::styled("  Tab / Shift+Tab ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Switch tabs (Movies, TV, Anime, Live TV, Watchlist)", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  ↑ / ↓ or k / j  ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Navigate items in catalog", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  /  or  s         ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Open Search bar (type '/update' to self-update!)", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  v               ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Open 100% Original HD Poster Picture", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  u  or  /update  ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Self-update SageMovies TUI from GitHub", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  Enter           ", Style::default().fg(Color::Yellow)),
            Span::styled("│ View item details, seasons, and episodes", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  p               ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Play current title or choose stream server", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  f               ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Toggle item in Watchlist ⭐", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  m               ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Cycle default media player (VLC, MPV, FFplay, Browser)", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  r               ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Refresh current catalog", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  Esc             ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Close modal or clear search", Style::default().fg(Color::White)),
        ]),
        Line::from(vec![
            Span::styled("  q  or  Ctrl+c   ", Style::default().fg(Color::Yellow)),
            Span::styled("│ Quit SageMovies TUI", Style::default().fg(Color::White)),
        ]),
        Line::from(""),
        Line::from(Span::styled("Press Esc or ? to close this help screen.", Style::default().fg(Color::DarkGray))),
    ];

    let help_widget = Paragraph::new(help_text).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" Help & Keyboard Shortcuts ")
            .border_style(Style::default().fg(Color::Yellow)),
    );

    f.render_widget(help_widget, popup_area);
}
