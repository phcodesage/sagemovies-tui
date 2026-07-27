use crate::app::{App, Modal};
use crate::models::{MediaType, VIDEO_SERVERS};
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

pub fn render_detail_modal(f: &mut Frame, area: Rect, app: &App) {
    let media = match &app.selected_media {
        Some(m) => m,
        None => return,
    };

    let popup_area = centered_rect(80, 80, area);
    f.render_widget(Clear, popup_area);

    match &app.modal {
        Modal::Detail => {
            let chunks = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Length(7), Constraint::Min(8), Constraint::Length(3)])
                .split(popup_area);

            let header_text = vec![
                Line::from(vec![
                    Span::styled(&media.title, Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                    Span::styled(format!(" ({})", media.display_year()), Style::default().fg(Color::Yellow)),
                ]),
                Line::from(vec![
                    Span::styled("Type: ", Style::default().fg(Color::Gray)),
                    Span::styled(format!("{}", media.media_type), Style::default().fg(Color::LightGreen)),
                    Span::styled("   Rating: ", Style::default().fg(Color::Gray)),
                    Span::styled(media.display_rating(), Style::default().fg(Color::Yellow)),
                ]),
                Line::from(vec![
                    Span::styled("ID: ", Style::default().fg(Color::DarkGray)),
                    Span::styled(media.id.to_string(), Style::default().fg(Color::DarkGray)),
                ]),
            ];

            let header_p = Paragraph::new(header_text)
                .block(Block::default().borders(Borders::ALL).title(" Title Details ").border_style(Style::default().fg(Color::Cyan)));
            f.render_widget(header_p, chunks[0]);

            let overview = Paragraph::new(media.overview.as_deref().unwrap_or("No detailed overview available for this title."))
                .block(Block::default().borders(Borders::ALL).title(" Overview "))
                .wrap(Wrap { trim: true });
            f.render_widget(overview, chunks[1]);

            let actions_text = if media.media_type == MediaType::Tv || media.media_type == MediaType::Anime {
                " [s] Select Seasons & Episodes  │  [p] Quick Play S1E1  │  [f] Favorite  │  [Esc] Close "
            } else {
                " [p] Play Movie Stream  │  [f] Favorite  │  [Esc] Close "
            };

            let actions_p = Paragraph::new(actions_text)
                .alignment(Alignment::Center)
                .block(Block::default().borders(Borders::ALL).border_style(Style::default().fg(Color::Yellow)));
            f.render_widget(actions_p, chunks[2]);
        }
        Modal::SeasonSelect { seasons, selected_season_idx } => {
            let season_items: Vec<ListItem> = seasons
                .iter()
                .map(|s| {
                    ListItem::new(Line::from(vec![
                        Span::styled(format!("Season {} ", s.season_number), Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                        Span::styled(format!("- {} ({} eps)", s.name, s.episode_count.unwrap_or(0)), Style::default().fg(Color::White)),
                    ]))
                })
                .collect();

            let list = List::new(season_items)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(format!(" Select Season for '{}' ", media.title))
                        .border_style(Style::default().fg(Color::Magenta)),
                )
                .highlight_style(Style::default().bg(Color::Rgb(40, 40, 80)).add_modifier(Modifier::BOLD))
                .highlight_symbol("▶ ");

            let mut state = ListState::default();
            state.select(Some(*selected_season_idx));
            f.render_stateful_widget(list, popup_area, &mut state);
        }
        Modal::EpisodeSelect { season_num, episodes, selected_ep_idx } => {
            let ep_items: Vec<ListItem> = episodes
                .iter()
                .map(|e| {
                    ListItem::new(Line::from(vec![
                        Span::styled(format!("Ep {:02}: ", e.episode_number), Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
                        Span::styled(&e.name, Style::default().fg(Color::White)),
                        Span::styled(format!("  {}", e.air_date.as_deref().unwrap_or("")), Style::default().fg(Color::DarkGray)),
                    ]))
                })
                .collect();

            let list = List::new(ep_items)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(format!(" Season {} Episodes - Press Enter to Play ", season_num))
                        .border_style(Style::default().fg(Color::Cyan)),
                )
                .highlight_style(Style::default().bg(Color::Rgb(40, 40, 80)).add_modifier(Modifier::BOLD))
                .highlight_symbol("▶ ");

            let mut state = ListState::default();
            state.select(Some(*selected_ep_idx));
            f.render_stateful_widget(list, popup_area, &mut state);
        }
        Modal::ServerSelect { selected_server_idx, season_num, episode_num } => {
            let server_items: Vec<ListItem> = VIDEO_SERVERS
                .iter()
                .map(|srv| {
                    ListItem::new(Line::from(vec![
                        Span::styled(format!("{:<25}", srv.name), Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
                        Span::styled(srv.description, Style::default().fg(Color::Gray)),
                    ]))
                })
                .collect();

            let target_str = match (season_num, episode_num) {
                (Some(s), Some(e)) => format!("S{} E{}", s, e),
                _ => "Movie Stream".to_string(),
            };

            let list = List::new(server_items)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(format!(" Choose Server Source for '{}' ({}) ", media.title, target_str))
                        .border_style(Style::default().fg(Color::Green)),
                )
                .highlight_style(Style::default().bg(Color::Rgb(30, 70, 30)).add_modifier(Modifier::BOLD))
                .highlight_symbol("▶ ");

            let mut state = ListState::default();
            state.select(Some(*selected_server_idx));
            f.render_stateful_widget(list, popup_area, &mut state);
        }
        _ => {}
    }
}

pub fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
