use crate::app::App;
use crate::models::MediaType;
use crate::poster::generate_ascii_fallback_poster;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

pub fn render_media_list(f: &mut Frame, area: Rect, app: &App) {
    if app.is_loading {
        let loading = Paragraph::new("\n\n   ⏳ Loading titles from SageMovies network...")
            .style(Style::default().fg(Color::Yellow))
            .block(Block::default().borders(Borders::ALL).title(" Media Catalog "));
        f.render_widget(loading, area);
        return;
    }

    if app.items.is_empty() {
        let empty = Paragraph::new("\n\n   📭 No media items found. Try searching with '/' or switching tabs.")
            .style(Style::default().fg(Color::DarkGray))
            .block(Block::default().borders(Borders::ALL).title(" Media Catalog "));
        f.render_widget(empty, area);
        return;
    }

    // Split area into left list (55%) and right preview panel (45%)
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(area);

    let list_items: Vec<ListItem> = app
        .items
        .iter()
        .enumerate()
        .map(|(idx, item)| {
            let is_selected = idx == app.selected_item_idx;
            let is_favorited = app.config.is_in_watchlist(item.id);

            let fav_star = if is_favorited { "★ " } else { "  " };

            let type_badge = match item.media_type {
                MediaType::Movie => "[Movie]",
                MediaType::Tv => "[TV]",
                MediaType::Anime => "[Anime]",
                MediaType::LiveTv => "[LIVE]",
            };

            let title_line = Line::from(vec![
                Span::styled(fav_star, Style::default().fg(Color::Yellow)),
                Span::styled(
                    format!("{:<6} ", type_badge),
                    Style::default().fg(match item.media_type {
                        MediaType::Movie => Color::Cyan,
                        MediaType::Tv => Color::Magenta,
                        MediaType::Anime => Color::LightRed,
                        MediaType::LiveTv => Color::Green,
                    }),
                ),
                Span::styled(
                    &item.title,
                    if is_selected {
                        Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
                    } else {
                        Style::default().fg(Color::Gray)
                    },
                ),
                Span::styled(
                    format!(" ({})", item.display_year()),
                    Style::default().fg(Color::DarkGray),
                ),
                Span::styled(
                    format!("  {}", item.display_rating()),
                    Style::default().fg(Color::Yellow),
                ),
            ]);

            ListItem::new(title_line)
        })
        .collect();

    let list = List::new(list_items)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" Catalog ({} titles) ", app.items.len()))
                .border_style(Style::default().fg(Color::Cyan)),
        )
        .highlight_style(
            Style::default()
                .bg(Color::Rgb(30, 45, 75))
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("▶ ");

    let mut state = ListState::default();
    state.select(Some(app.selected_item_idx));
    f.render_stateful_widget(list, chunks[0], &mut state);

    // Right Preview Panel with Movie Poster & Metadata
    if let Some(selected) = app.get_selected_item() {
        let preview_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(10), Constraint::Length(12)])
            .split(chunks[1]);

        let is_fav = app.config.is_in_watchlist(selected.id);

        // Poster widget: check if cached image lines exist, else generated fallback
        let poster_lines = if let Some(path) = &selected.poster_path {
            if let Some(cached_lines) = app.poster_cache.get(path) {
                cached_lines.clone()
            } else {
                generate_ascii_fallback_poster(&selected.title, &selected.display_year())
            }
        } else {
            generate_ascii_fallback_poster(&selected.title, &selected.display_year())
        };

        let poster_p = Paragraph::new(poster_lines)
            .alignment(ratatui::layout::Alignment::Center)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" 🖼️ Movie Poster ")
                    .border_style(Style::default().fg(Color::LightMagenta)),
            );
        f.render_widget(poster_p, preview_chunks[0]);

        // Metadata widget
        let preview_text = vec![
            Line::from(vec![
                Span::styled("Title: ", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                Span::styled(&selected.title, Style::default().fg(Color::White).add_modifier(Modifier::BOLD)),
            ]),
            Line::from(vec![
                Span::styled("Type: ", Style::default().fg(Color::Cyan)),
                Span::styled(format!("{}", selected.media_type), Style::default().fg(Color::Yellow)),
                Span::styled("  Year: ", Style::default().fg(Color::Cyan)),
                Span::styled(selected.display_year(), Style::default().fg(Color::LightGreen)),
                Span::styled("  Rating: ", Style::default().fg(Color::Cyan)),
                Span::styled(selected.display_rating(), Style::default().fg(Color::Yellow)),
                Span::styled(
                    if is_fav { " [⭐ Favorite]" } else { "" },
                    Style::default().fg(Color::Yellow),
                ),
            ]),
            Line::from(Span::styled(
                selected.overview.as_deref().unwrap_or("No description available."),
                Style::default().fg(Color::Gray),
            )),
            Line::from(""),
            Line::from(vec![
                Span::styled("Controls: ", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                Span::styled("[Enter] Details | [p] Play | [f] Favorite | [/] Search", Style::default().fg(Color::White)),
            ]),
        ];

        let meta_p = Paragraph::new(preview_text)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" Details ")
                    .border_style(Style::default().fg(Color::Cyan)),
            )
            .wrap(Wrap { trim: true });

        f.render_widget(meta_p, preview_chunks[1]);
    }
}
