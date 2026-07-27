mod app;
mod config;
mod iptv;
mod models;
mod player;
mod poster;
mod tmdb;
mod ui;

use app::{App, InputMode, Modal, Tab};
use iptv::get_curated_live_channels;
use models::{MediaType, VIDEO_SERVERS};

use anyhow::Result;
use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{backend::CrosstermBackend, Terminal};
use std::io::{self, Write};
use std::process::Command;
use tokio::sync::mpsc;

#[derive(Parser, Debug)]
#[command(name = "sagemovies-tui", version = env!("CARGO_PKG_VERSION"), author = "Rechcel Toledo & Antigravity", about = "Stream Movies, TV Shows, Anime, and Live TV directly from your terminal.")]
struct CliArgs {
    /// Initial search query
    #[arg(short, long)]
    query: Option<String>,

    /// Preferred media player (vlc, mpv, ffplay, browser)
    #[arg(short, long)]
    player: Option<String>,

    /// Category to open (movies, tv, anime, livetv, watchlist)
    #[arg(short, long)]
    category: Option<String>,

    /// Self-update sagemovies-tui to the latest version from GitHub
    #[arg(short, long)]
    update: bool,
}

pub enum AppEvent {
    Input(event::KeyEvent),
    FetchMoviesSuccess(Vec<models::MediaItem>),
    FetchTvSuccess(Vec<models::MediaItem>),
    FetchAnimeSuccess(Vec<models::MediaItem>),
    SearchSuccess(Vec<models::MediaItem>),
    SeasonsSuccess(Vec<models::TvSeason>),
    EpisodesSuccess(i32, Vec<models::TvEpisode>),
    PosterLoaded(String, Vec<u8>, Option<String>),
    UpdateStarted,
    UpdateSuccess,
    UpdateError(String),
    FetchError(String),
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = CliArgs::parse();

    if args.update {
        println!("🔄 Updating SageMovies TUI to the latest version from GitHub...");
        run_update_process()?;
        return Ok(());
    }

    let mut app = App::new();

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    if let Some(p) = args.player {
        match p.to_lowercase().as_str() {
            "vlc" => app.preferred_player = player::MediaPlayer::Vlc,
            "mpv" => app.preferred_player = player::MediaPlayer::Mpv,
            "ffplay" => app.preferred_player = player::MediaPlayer::Ffplay,
            "browser" => app.preferred_player = player::MediaPlayer::Browser,
            _ => {}
        }
    }

    if let Some(cat) = args.category {
        match cat.to_lowercase().as_str() {
            "movies" => app.active_tab = Tab::Movies,
            "tv" => app.active_tab = Tab::TvSeries,
            "anime" => app.active_tab = Tab::Anime,
            "livetv" | "live" => app.active_tab = Tab::LiveTv,
            "watchlist" => app.active_tab = Tab::Watchlist,
            _ => {}
        }
    }

    // Channel for async events
    let (tx, mut rx) = mpsc::channel::<AppEvent>(100);

    // Initial data fetch
    trigger_tab_fetch(&app, tx.clone());

    if let Some(q) = args.query {
        app.search_query = q.clone();
        trigger_search(q, app.tmdb.clone(), tx.clone());
    }

    // Input listening thread
    let tx_event = tx.clone();
    tokio::spawn(async move {
        loop {
            if event::poll(std::time::Duration::from_millis(50)).unwrap_or(false) {
                if let Ok(Event::Key(key)) = event::read() {
                    let _ = tx_event.send(AppEvent::Input(key)).await;
                }
            }
        }
    });

    // Track which poster we last rendered inline to avoid redundant writes
    let mut last_inline_poster: Option<String> = None;

    // Main loop
    loop {
        // Trigger poster load for currently highlighted title
        trigger_poster_fetch(&app, tx.clone());

        terminal.draw(|f| ui::render(f, &mut app))?;

        // After ratatui draw completes, render the poster image directly using iTerm2 protocol
        render_poster_inline(&app, &mut last_inline_poster);

        if let Some(event) = rx.recv().await {
            match event {
                AppEvent::Input(key) => {
                    if handle_key_input(&mut app, key, tx.clone()).await? {
                        break;
                    }
                }
                AppEvent::FetchMoviesSuccess(items) => {
                    app.is_loading = false;
                    app.items = items;
                    app.status_message = Some(format!("Loaded {} popular movies.", app.items.len()));
                    last_inline_poster = None;
                }
                AppEvent::FetchTvSuccess(items) => {
                    app.is_loading = false;
                    app.items = items;
                    app.status_message = Some(format!("Loaded {} popular TV series.", app.items.len()));
                    last_inline_poster = None;
                }
                AppEvent::FetchAnimeSuccess(items) => {
                    app.is_loading = false;
                    app.items = items;
                    app.status_message = Some(format!("Loaded {} anime titles.", app.items.len()));
                    last_inline_poster = None;
                }
                AppEvent::SearchSuccess(items) => {
                    app.is_loading = false;
                    app.items = items;
                    app.status_message = Some(format!("Found {} search results for '{}'.", app.items.len(), app.search_query));
                    last_inline_poster = None;
                }
                AppEvent::SeasonsSuccess(seasons) => {
                    app.is_loading = false;
                    if seasons.is_empty() {
                        app.status_message = Some("No season data found for this series.".to_string());
                    } else {
                        app.modal = Modal::SeasonSelect {
                            seasons,
                            selected_season_idx: 0,
                        };
                    }
                }
                AppEvent::EpisodesSuccess(season_num, episodes) => {
                    app.is_loading = false;
                    app.modal = Modal::EpisodeSelect {
                        season_num,
                        episodes,
                        selected_ep_idx: 0,
                    };
                }
                AppEvent::PosterLoaded(poster_path, png_bytes, local_path) => {
                    app.poster_manager.insert(poster_path, png_bytes, local_path);
                    last_inline_poster = None; // Force re-render
                }
                AppEvent::UpdateStarted => {
                    app.is_loading = true;
                    app.status_message = Some("🔄 Self-updating SageMovies TUI from GitHub...".to_string());
                }
                AppEvent::UpdateSuccess => {
                    app.is_loading = false;
                    app.status_message = Some("✅ Successfully updated to the latest version! Please restart app.".to_string());
                }
                AppEvent::UpdateError(err) => {
                    app.is_loading = false;
                    app.status_message = Some(format!("❌ Update failed: {}", err));
                }
                AppEvent::FetchError(err) => {
                    app.is_loading = false;
                    app.status_message = Some(format!("Error fetching data: {}", err));
                }
            }
        }
    }

    // Cleanup terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    println!("Thank you for using SageMovies TUI!");
    Ok(())
}

/// Render the poster image directly to stdout using iTerm2 inline image protocol
/// after ratatui has finished drawing the frame.
fn render_poster_inline(app: &App, last_rendered: &mut Option<String>) {
    let rect = match app.poster_rect {
        Some(r) if r.width > 0 && r.height > 0 => r,
        _ => return,
    };

    let item = match app.get_selected_item() {
        Some(i) => i,
        None => return,
    };

    let poster_path = match &item.poster_path {
        Some(p) => p,
        None => return,
    };

    // Skip if we already rendered this exact poster
    if let Some(ref last) = last_rendered {
        if last == poster_path {
            return;
        }
    }

    let data = match app.poster_manager.get(poster_path) {
        Some(d) if !d.raw_png_bytes.is_empty() => d,
        _ => return,
    };

    let mut stdout = io::stdout();
    if poster::render_inline_image(&mut stdout, rect, &data.raw_png_bytes).is_ok() {
        *last_rendered = Some(poster_path.clone());
    }
}

fn run_update_process() -> Result<()> {
    let repo_url = "https://github.com/phcodesage/sagemovies-tui.git";

    if Command::new("cargo").arg("--version").output().map(|o| o.status.success()).unwrap_or(false) {
        println!("📦 Updating binary using Cargo...");
        let status = Command::new("cargo")
            .arg("install")
            .arg("--git")
            .arg(repo_url)
            .arg("--force")
            .status()?;

        if status.success() {
            println!("✅ Successfully updated SageMovies TUI to latest version!");
            return Ok(());
        }
    }

    println!("📥 Updating via curl install script...");
    let status = Command::new("bash")
        .arg("-c")
        .arg("curl -fsSL https://raw.githubusercontent.com/phcodesage/sagemovies-tui/main/install.sh | bash")
        .status()?;

    if status.success() {
        println!("✅ Successfully updated SageMovies TUI!");
    } else {
        println!("❌ Failed to update SageMovies TUI.");
    }

    Ok(())
}

fn trigger_self_update(tx: mpsc::Sender<AppEvent>) {
    tokio::spawn(async move {
        let _ = tx.send(AppEvent::UpdateStarted).await;
        match run_update_process() {
            Ok(_) => {
                let _ = tx.send(AppEvent::UpdateSuccess).await;
            }
            Err(e) => {
                let _ = tx.send(AppEvent::UpdateError(e.to_string())).await;
            }
        }
    });
}

fn trigger_poster_fetch(app: &App, tx: mpsc::Sender<AppEvent>) {
    if let Some(item) = app.get_selected_item() {
        if let Some(poster_path) = &item.poster_path {
            if app.poster_manager.get(poster_path).is_none() {
                let path = poster_path.clone();
                tokio::spawn(async move {
                    if let Ok((path, png_bytes, local_path)) = poster::fetch_poster_image(path).await {
                        let _ = tx.send(AppEvent::PosterLoaded(path, png_bytes, local_path)).await;
                    }
                });
            }
        }
    }
}

fn trigger_tab_fetch(app: &App, tx: mpsc::Sender<AppEvent>) {
    let tmdb = app.tmdb.clone();
    match app.active_tab {
        Tab::Movies => {
            tokio::spawn(async move {
                match tmdb.fetch_trending_movies().await {
                    Ok(items) => { let _ = tx.send(AppEvent::FetchMoviesSuccess(items)).await; }
                    Err(e) => { let _ = tx.send(AppEvent::FetchError(e.to_string())).await; }
                }
            });
        }
        Tab::TvSeries => {
            tokio::spawn(async move {
                match tmdb.fetch_trending_tv().await {
                    Ok(items) => { let _ = tx.send(AppEvent::FetchTvSuccess(items)).await; }
                    Err(e) => { let _ = tx.send(AppEvent::FetchError(e.to_string())).await; }
                }
            });
        }
        Tab::Anime => {
            tokio::spawn(async move {
                match tmdb.fetch_anime().await {
                    Ok(items) => { let _ = tx.send(AppEvent::FetchAnimeSuccess(items)).await; }
                    Err(e) => { let _ = tx.send(AppEvent::FetchError(e.to_string())).await; }
                }
            });
        }
        Tab::LiveTv => {
            let channels = get_curated_live_channels();
            let _ = tx.try_send(AppEvent::FetchMoviesSuccess(channels));
        }
        Tab::Watchlist => {
            let watchlist = app.config.watchlist.clone();
            let _ = tx.try_send(AppEvent::FetchMoviesSuccess(watchlist));
        }
    }
}

fn trigger_search(query: String, tmdb: tmdb::TmdbClient, tx: mpsc::Sender<AppEvent>) {
    tokio::spawn(async move {
        match tmdb.search(&query).await {
            Ok(items) => { let _ = tx.send(AppEvent::SearchSuccess(items)).await; }
            Err(e) => { let _ = tx.send(AppEvent::FetchError(e.to_string())).await; }
        }
    });
}

async fn handle_key_input(app: &mut App, key: event::KeyEvent, tx: mpsc::Sender<AppEvent>) -> Result<bool> {
    if app.input_mode == InputMode::Search {
        match key.code {
            KeyCode::Enter => {
                app.input_mode = InputMode::Normal;
                let trimmed = app.search_query.trim().to_lowercase();
                if trimmed == "/update" || trimmed == "update" {
                    app.search_query.clear();
                    trigger_self_update(tx);
                } else if !app.search_query.trim().is_empty() {
                    app.is_loading = true;
                    trigger_search(app.search_query.clone(), app.tmdb.clone(), tx);
                }
            }
            KeyCode::Esc => {
                app.input_mode = InputMode::Normal;
            }
            KeyCode::Backspace => {
                app.search_query.pop();
            }
            KeyCode::Char(c) => {
                app.search_query.push(c);
            }
            _ => {}
        }
        return Ok(false);
    }

    // Normal mode key events
    match key.code {
        KeyCode::Char('q') => return Ok(true),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => return Ok(true),
        KeyCode::Esc => {
            if app.modal != Modal::None {
                app.modal = Modal::None;
            } else if !app.search_query.is_empty() {
                app.search_query.clear();
                app.is_loading = true;
                trigger_tab_fetch(app, tx);
            }
        }
        KeyCode::Tab => {
            app.next_tab();
            app.is_loading = true;
            trigger_tab_fetch(app, tx);
        }
        KeyCode::BackTab => {
            app.prev_tab();
            app.is_loading = true;
            trigger_tab_fetch(app, tx);
        }
        KeyCode::Down | KeyCode::Char('j') => {
            match &mut app.modal {
                Modal::SeasonSelect { seasons, selected_season_idx } => {
                    if !seasons.is_empty() {
                        *selected_season_idx = (*selected_season_idx + 1) % seasons.len();
                    }
                }
                Modal::EpisodeSelect { episodes, selected_ep_idx, .. } => {
                    if !episodes.is_empty() {
                        *selected_ep_idx = (*selected_ep_idx + 1) % episodes.len();
                    }
                }
                Modal::ServerSelect { selected_server_idx, .. } => {
                    *selected_server_idx = (*selected_server_idx + 1) % VIDEO_SERVERS.len();
                }
                Modal::None | Modal::Detail | Modal::Help => {
                    app.next_item();
                }
            }
        }
        KeyCode::Up | KeyCode::Char('k') => {
            match &mut app.modal {
                Modal::SeasonSelect { seasons, selected_season_idx } => {
                    if !seasons.is_empty() {
                        if *selected_season_idx == 0 {
                            *selected_season_idx = seasons.len() - 1;
                        } else {
                            *selected_season_idx -= 1;
                        }
                    }
                }
                Modal::EpisodeSelect { episodes, selected_ep_idx, .. } => {
                    if !episodes.is_empty() {
                        if *selected_ep_idx == 0 {
                            *selected_ep_idx = episodes.len() - 1;
                        } else {
                            *selected_ep_idx -= 1;
                        }
                    }
                }
                Modal::ServerSelect { selected_server_idx, .. } => {
                    if *selected_server_idx == 0 {
                        *selected_server_idx = VIDEO_SERVERS.len() - 1;
                    } else {
                        *selected_server_idx -= 1;
                    }
                }
                Modal::None | Modal::Detail | Modal::Help => {
                    app.prev_item();
                }
            }
        }
        KeyCode::Char('/') | KeyCode::Char('s') if app.modal == Modal::None => {
            app.input_mode = InputMode::Search;
        }
        KeyCode::Char('u') => {
            trigger_self_update(tx);
        }
        KeyCode::Char('v') => {
            if let Some(item) = app.get_selected_item().cloned() {
                if let Some(poster_path) = &item.poster_path {
                    if let Some(data) = app.poster_manager.get(poster_path) {
                        if let Some(local_path) = &data.local_file_path {
                            poster::open_original_hd_picture(local_path);
                            app.status_message = Some(format!("🖼️ Opened original HD poster for '{}'", item.title));
                        } else {
                            app.status_message = Some("🖼️ Poster is still downloading... try again.".to_string());
                        }
                    }
                }
            }
        }
        KeyCode::Char('f') => {
            app.toggle_watchlist_selected();
        }
        KeyCode::Char('m') => {
            app.cycle_player();
        }
        KeyCode::Char('r') => {
            app.is_loading = true;
            trigger_tab_fetch(app, tx);
        }
        KeyCode::Char('?') => {
            app.modal = match app.modal {
                Modal::Help => Modal::None,
                _ => Modal::Help,
            };
        }
        KeyCode::Enter => {
            match app.modal.clone() {
                Modal::None => {
                    app.open_selected_detail();
                }
                Modal::Detail => {
                    if let Some(media) = &app.selected_media {
                        if media.media_type == MediaType::Tv || media.media_type == MediaType::Anime {
                            app.is_loading = true;
                            let tmdb = app.tmdb.clone();
                            let tv_id = media.id;
                            let tx_c = tx.clone();
                            tokio::spawn(async move {
                                match tmdb.fetch_tv_seasons(tv_id).await {
                                    Ok(seasons) => { let _ = tx_c.send(AppEvent::SeasonsSuccess(seasons)).await; }
                                    Err(e) => { let _ = tx_c.send(AppEvent::FetchError(e.to_string())).await; }
                                }
                            });
                        } else {
                            app.modal = Modal::ServerSelect {
                                season_num: None,
                                episode_num: None,
                                selected_server_idx: 0,
                            };
                        }
                    }
                }
                Modal::SeasonSelect { seasons, selected_season_idx } => {
                    if let (Some(media), Some(season)) = (&app.selected_media, seasons.get(selected_season_idx)) {
                        app.is_loading = true;
                        let tmdb = app.tmdb.clone();
                        let tv_id = media.id;
                        let s_num = season.season_number;
                        let tx_c = tx.clone();
                        tokio::spawn(async move {
                            match tmdb.fetch_season_episodes(tv_id, s_num).await {
                                Ok(eps) => { let _ = tx_c.send(AppEvent::EpisodesSuccess(s_num, eps)).await; }
                                Err(e) => { let _ = tx_c.send(AppEvent::FetchError(e.to_string())).await; }
                            }
                        });
                    }
                }
                Modal::EpisodeSelect { season_num, episodes, selected_ep_idx } => {
                    if let Some(ep) = episodes.get(selected_ep_idx) {
                        app.modal = Modal::ServerSelect {
                            season_num: Some(season_num),
                            episode_num: Some(ep.episode_number),
                            selected_server_idx: 0,
                        };
                    }
                }
                Modal::ServerSelect { season_num, episode_num, selected_server_idx } => {
                    if let Some(item) = app.selected_media.clone() {
                        app.play_item(item, season_num, episode_num, selected_server_idx);
                    }
                }
                Modal::Help => {
                    app.modal = Modal::None;
                }
            }
        }
        KeyCode::Char('p') => {
            if let Some(item) = app.get_selected_item().cloned() {
                app.selected_media = Some(item.clone());
                app.modal = Modal::ServerSelect {
                    season_num: Some(1),
                    episode_num: Some(1),
                    selected_server_idx: 0,
                };
            }
        }
        _ => {}
    }

    Ok(false)
}
