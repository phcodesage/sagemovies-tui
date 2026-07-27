use crate::config::AppConfig;
use crate::models::{build_embed_url, MediaItem, TvEpisode, TvSeason, VIDEO_SERVERS};
use crate::player::{MediaPlayer, PlayerLauncher};
use crate::poster::PosterManager;
use crate::tmdb::TmdbClient;
use ratatui::layout::Rect;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Movies = 0,
    TvSeries = 1,
    Anime = 2,
    LiveTv = 3,
    Watchlist = 4,
}

impl Tab {
    pub const ALL: &'static [Tab] = &[
        Tab::Movies,
        Tab::TvSeries,
        Tab::Anime,
        Tab::LiveTv,
        Tab::Watchlist,
    ];

    pub fn title(&self) -> &'static str {
        match self {
            Tab::Movies => "🎬 Movies",
            Tab::TvSeries => "📺 TV Series",
            Tab::Anime => "🐉 Anime",
            Tab::LiveTv => "📡 Live TV",
            Tab::Watchlist => "⭐ Watchlist",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    Search,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Modal {
    None,
    Detail,
    SeasonSelect {
        seasons: Vec<TvSeason>,
        selected_season_idx: usize,
    },
    EpisodeSelect {
        season_num: i32,
        episodes: Vec<TvEpisode>,
        selected_ep_idx: usize,
    },
    ServerSelect {
        season_num: Option<i32>,
        episode_num: Option<i32>,
        selected_server_idx: usize,
    },
    Help,
}

pub struct App {
    pub active_tab: Tab,
    pub input_mode: InputMode,
    pub search_query: String,
    pub items: Vec<MediaItem>,
    pub selected_item_idx: usize,
    pub is_loading: bool,
    pub status_message: Option<String>,
    pub modal: Modal,
    pub selected_media: Option<MediaItem>,

    // Client, config & poster manager
    pub tmdb: TmdbClient,
    pub config: AppConfig,
    pub preferred_player: MediaPlayer,
    pub poster_manager: PosterManager,

    // Poster area rect for direct inline image rendering
    pub poster_rect: Option<Rect>,
}

impl App {
    pub fn new() -> Self {
        let config = AppConfig::load();
        let preferred_player = match config.default_player.as_deref() {
            Some("mpv-terminal") => MediaPlayer::MpvTerminal,
            Some("vlc") => MediaPlayer::Vlc,
            Some("mpv") => MediaPlayer::Mpv,
            Some("ffplay") => MediaPlayer::Ffplay,
            Some("browser") => MediaPlayer::Browser,
            _ => MediaPlayer::Auto,
        };

        Self {
            active_tab: Tab::Movies,
            input_mode: InputMode::Normal,
            search_query: String::new(),
            items: Vec::new(),
            selected_item_idx: 0,
            is_loading: false,
            status_message: Some("Welcome to SageMovies TUI! Press '?' for help, '/' to search.".to_string()),
            modal: Modal::None,
            selected_media: None,
            tmdb: TmdbClient::new(),
            config,
            preferred_player,
            poster_manager: PosterManager::new(),
            poster_rect: None,
        }
    }

    pub fn next_tab(&mut self) {
        let current = self.active_tab as usize;
        let next = (current + 1) % Tab::ALL.len();
        self.active_tab = Tab::ALL[next];
        self.selected_item_idx = 0;
        self.modal = Modal::None;
    }

    pub fn prev_tab(&mut self) {
        let current = self.active_tab as usize;
        let prev = if current == 0 {
            Tab::ALL.len() - 1
        } else {
            current - 1
        };
        self.active_tab = Tab::ALL[prev];
        self.selected_item_idx = 0;
        self.modal = Modal::None;
    }

    pub fn next_item(&mut self) {
        if !self.items.is_empty() {
            self.selected_item_idx = (self.selected_item_idx + 1) % self.items.len();
        }
    }

    pub fn prev_item(&mut self) {
        if !self.items.is_empty() {
            if self.selected_item_idx == 0 {
                self.selected_item_idx = self.items.len() - 1;
            } else {
                self.selected_item_idx -= 1;
            }
        }
    }

    pub fn get_selected_item(&self) -> Option<&MediaItem> {
        self.items.get(self.selected_item_idx)
    }

    pub fn toggle_watchlist_selected(&mut self) {
        if let Some(item) = self.get_selected_item().cloned() {
            let added = self.config.toggle_watchlist(item.clone());
            if added {
                self.status_message = Some(format!("Added '{}' to Watchlist ⭐", item.title));
            } else {
                self.status_message = Some(format!("Removed '{}' from Watchlist", item.title));
            }
            if self.active_tab == Tab::Watchlist {
                self.items = self.config.watchlist.clone();
            }
        }
    }

    pub fn cycle_player(&mut self) {
        let players = PlayerLauncher::find_available_players();
        let current_pos = players.iter().position(|p| p == &self.preferred_player).unwrap_or(0);
        let next_pos = (current_pos + 1) % players.len();
        self.preferred_player = players[next_pos].clone();
        self.config.default_player = Some(match self.preferred_player {
            MediaPlayer::MpvTerminal => "mpv-terminal".to_string(),
            MediaPlayer::Vlc => "vlc".to_string(),
            MediaPlayer::Mpv => "mpv".to_string(),
            MediaPlayer::Ffplay => "ffplay".to_string(),
            MediaPlayer::Browser => "browser".to_string(),
            MediaPlayer::Auto => "auto".to_string(),
        });
        let _ = self.config.save();
        self.status_message = Some(format!("Default player set to: {}", self.preferred_player));
    }

    pub fn open_selected_detail(&mut self) {
        if let Some(item) = self.get_selected_item().cloned() {
            self.selected_media = Some(item);
            self.modal = Modal::Detail;
        }
    }

    pub fn play_item(&mut self, item: MediaItem, season: Option<i32>, episode: Option<i32>, server_idx: usize) {
        let server = &VIDEO_SERVERS[server_idx % VIDEO_SERVERS.len()];

        let target_url = if let Some(direct_stream) = &item.stream_url {
            direct_stream.clone()
        } else {
            build_embed_url(server.id, &item.media_type, item.id, season, episode)
        };

        self.config.add_history(item.clone(), season, episode);

        match PlayerLauncher::launch(&target_url, &self.preferred_player) {
            Ok(msg) => {
                self.status_message = Some(format!("▶ {} ({})", msg, item.title));
            }
            Err(e) => {
                self.status_message = Some(format!("❌ Error playing stream: {}", e));
            }
        }

        self.modal = Modal::None;
    }
}
