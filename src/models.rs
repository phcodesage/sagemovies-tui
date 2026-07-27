use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum MediaType {
    Movie,
    Tv,
    Anime,
    LiveTv,
}

impl std::fmt::Display for MediaType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MediaType::Movie => write!(f, "Movie"),
            MediaType::Tv => write!(f, "TV Show"),
            MediaType::Anime => write!(f, "Anime"),
            MediaType::LiveTv => write!(f, "Live TV"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MediaItem {
    pub id: i64,
    pub title: String,
    pub original_title: Option<String>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
    pub backdrop_path: Option<String>,
    pub media_type: MediaType,
    pub release_date: Option<String>,
    pub vote_average: Option<f64>,
    pub vote_count: Option<u64>,
    pub genre_ids: Option<Vec<u64>>,
    pub stream_url: Option<String>,
}

impl MediaItem {
    pub fn display_year(&self) -> String {
        self.release_date
            .as_ref()
            .and_then(|d| d.split('-').next())
            .unwrap_or("N/A")
            .to_string()
    }

    pub fn display_rating(&self) -> String {
        match self.vote_average {
            Some(v) if v > 0.0 => format!("★ {:.1}", v),
            _ => "★ N/A".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TvSeason {
    pub season_number: i32,
    pub name: String,
    pub episode_count: Option<i32>,
    pub overview: Option<String>,
    pub poster_path: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TvEpisode {
    pub episode_number: i32,
    pub season_number: i32,
    pub name: String,
    pub overview: Option<String>,
    pub still_path: Option<String>,
    pub vote_average: Option<f64>,
    pub air_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct VideoServer {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
}

pub const VIDEO_SERVERS: &[VideoServer] = &[
    VideoServer {
        id: "videasy",
        name: "Videasy (Recommended)",
        description: "Fast & clean stream player",
    },
    VideoServer {
        id: "2embed",
        name: "2Embed (Reliable)",
        description: "Multi-server backup embed",
    },
    VideoServer {
        id: "vidsrc.me",
        name: "Vidsrc.me (Subtitles)",
        description: "Includes subtitle tracks",
    },
    VideoServer {
        id: "superembed",
        name: "SuperEmbed (Backup)",
        description: "Alternative multi-source mirror",
    },
];

pub fn build_embed_url(
    server_id: &str,
    media_type: &MediaType,
    tmdb_id: i64,
    season: Option<i32>,
    episode: Option<i32>,
) -> String {
    let type_str = match media_type {
        MediaType::Tv | MediaType::Anime => "tv",
        _ => "movie",
    };

    match server_id {
        "2embed" => {
            if type_str == "tv" {
                let s = season.unwrap_or(1);
                let e = episode.unwrap_or(1);
                format!("https://www.2embed.cc/embedtv/{}&s={}&e={}", tmdb_id, s, e)
            } else {
                format!("https://www.2embed.cc/embed/{}", tmdb_id)
            }
        }
        "vidsrc.me" => {
            if type_str == "tv" {
                let s = season.unwrap_or(1);
                let e = episode.unwrap_or(1);
                format!(
                    "https://vidsrc.me/embed/tv?tmdb={}&season={}&episode={}",
                    tmdb_id, s, e
                )
            } else {
                format!("https://vidsrc.me/embed/movie?tmdb={}", tmdb_id)
            }
        }
        "superembed" => {
            format!("https://multiembed.mov/?video_id={}&tmdb=1", tmdb_id)
        }
        _ => {
            // Default: Videasy
            if type_str == "tv" {
                let s = season.unwrap_or(1);
                let e = episode.unwrap_or(1);
                format!(
                    "https://player.videasy.net/tv/{}/{}/{}?ads_behavior=background",
                    tmdb_id, s, e
                )
            } else {
                format!(
                    "https://player.videasy.net/movie/{}?ads_behavior=background",
                    tmdb_id
                )
            }
        }
    }
}
