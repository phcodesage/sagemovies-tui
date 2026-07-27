use crate::app::{App, Tab};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph, Tabs},
    Frame,
};

pub fn render_header(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Length(2)])
        .split(area);

    // Title banner
    let title = Line::from(vec![
        Span::styled(" 🎬 SAGE", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::styled("MOVIES ", Style::default().fg(Color::LightMagenta).add_modifier(Modifier::BOLD)),
        Span::styled("TUI ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::styled(format!("v{} ", env!("CARGO_PKG_VERSION")), Style::default().fg(Color::DarkGray)),
        Span::styled(format!(" │ Player: {} ", app.preferred_player), Style::default().fg(Color::Green)),
    ]);

    let banner = Paragraph::new(title)
        .alignment(Alignment::Left)
        .block(Block::default().borders(Borders::ALL).title(" Terminal Media Experience ").border_style(Style::default().fg(Color::Cyan)));

    f.render_widget(banner, chunks[0]);

    // Navigation Tabs
    let titles: Vec<Line> = Tab::ALL
        .iter()
        .map(|t| Line::from(t.title()))
        .collect();

    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::BOTTOM))
        .select(app.active_tab as usize)
        .style(Style::default().fg(Color::Gray))
        .highlight_style(
            Style::default()
                .fg(Color::LightMagenta)
                .add_modifier(Modifier::BOLD)
                .add_modifier(Modifier::UNDERLINED),
        );

    f.render_widget(tabs, chunks[1]);
}
