use crate::models::{MediaItem, MediaType, TvEpisode, TvSeason};
use anyhow::{Context, Result};
use reqwest::Client;
use serde::Deserialize;

const TMDB_API_KEY: &str = "22e53edb1a8c65ff2bbc47d95a34803c";
const BASE_URL: &str = "https://api.themoviedb.org/3";

#[derive(Clone)]
pub struct TmdbClient {
    client: Client,
}

#[derive(Deserialize)]
struct TmdbListResponse {
    results: Vec<TmdbMediaItemResponse>,
}

#[derive(Deserialize)]
struct TmdbMediaItemResponse {
    id: i64,
    title: Option<String>,
    name: Option<String>,
    original_title: Option<String>,
    overview: Option<String>,
    poster_path: Option<String>,
    backdrop_path: Option<String>,
    release_date: Option<String>,
    first_air_date: Option<String>,
    vote_average: Option<f64>,
    vote_count: Option<u64>,
    genre_ids: Option<Vec<u64>>,
    media_type: Option<String>,
}

#[derive(Deserialize)]
struct TvDetailResponse {
    seasons: Option<Vec<TmdbSeasonResponse>>,
}

#[derive(Deserialize)]
struct TmdbSeasonResponse {
    season_number: i32,
    name: String,
    episode_count: Option<i32>,
    overview: Option<String>,
    poster_path: Option<String>,
}

#[derive(Deserialize)]
struct SeasonDetailResponse {
    episodes: Vec<TmdbEpisodeResponse>,
}

#[derive(Deserialize)]
struct TmdbEpisodeResponse {
    episode_number: i32,
    season_number: i32,
    name: String,
    overview: Option<String>,
    still_path: Option<String>,
    vote_average: Option<f64>,
    air_date: Option<String>,
}

impl TmdbClient {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(10))
                .build()
                .unwrap_or_default(),
        }
    }

    pub async fn fetch_trending_movies(&self) -> Result<Vec<MediaItem>> {
        let url = format!("{}/trending/movie/day?api_key={}", BASE_URL, TMDB_API_KEY);
        let res: TmdbListResponse = self.client.get(&url).send().await?.json().await?;
        Ok(res
            .results
            .into_iter()
            .map(|item| map_item(item, MediaType::Movie))
            .collect())
    }

    pub async fn fetch_popular_movies(&self) -> Result<Vec<MediaItem>> {
        let url = format!("{}/movie/popular?api_key={}", BASE_URL, TMDB_API_KEY);
        let res: TmdbListResponse = self.client.get(&url).send().await?.json().await?;
        Ok(res
            .results
            .into_iter()
            .map(|item| map_item(item, MediaType::Movie))
            .collect())
    }

    pub async fn fetch_trending_tv(&self) -> Result<Vec<MediaItem>> {
        let url = format!("{}/trending/tv/day?api_key={}", BASE_URL, TMDB_API_KEY);
        let res: TmdbListResponse = self.client.get(&url).send().await?.json().await?;
        Ok(res
            .results
            .into_iter()
            .map(|item| map_item(item, MediaType::Tv))
            .collect())
    }

    pub async fn fetch_popular_tv(&self) -> Result<Vec<MediaItem>> {
        let url = format!("{}/tv/popular?api_key={}", BASE_URL, TMDB_API_KEY);
        let res: TmdbListResponse = self.client.get(&url).send().await?.json().await?;
        Ok(res
            .results
            .into_iter()
            .map(|item| map_item(item, MediaType::Tv))
            .collect())
    }

    pub async fn fetch_anime(&self) -> Result<Vec<MediaItem>> {
        // Animation genre ID is 16
        let url = format!(
            "{}/discover/tv?api_key={}&with_genres=16&sort_by=popularity.desc",
            BASE_URL, TMDB_API_KEY
        );
        let res: TmdbListResponse = self.client.get(&url).send().await?.json().await?;
        Ok(res
            .results
            .into_iter()
            .map(|item| map_item(item, MediaType::Anime))
            .collect())
    }

    pub async fn search(&self, query: &str) -> Result<Vec<MediaItem>> {
        let mut results = Vec::new();

        let movie_url = format!(
            "{}/search/movie?api_key={}&query={}",
            BASE_URL,
            TMDB_API_KEY,
            urlencoding::encode(query)
        );
        if let Ok(resp) = self.client.get(&movie_url).send().await {
            if let Ok(res) = resp.json::<TmdbListResponse>().await {
                for item in res.results {
                    results.push(map_item(item, MediaType::Movie));
                }
            }
        }

        let tv_url = format!(
            "{}/search/tv?api_key={}&query={}",
            BASE_URL,
            TMDB_API_KEY,
            urlencoding::encode(query)
        );
        if let Ok(resp) = self.client.get(&tv_url).send().await {
            if let Ok(res) = resp.json::<TmdbListResponse>().await {
                for item in res.results {
                    let is_anime = item
                        .genre_ids
                        .as_ref()
                        .map(|g| g.contains(&16u64))
                        .unwrap_or(false);
                    let media_type = if is_anime {
                        MediaType::Anime
                    } else {
                        MediaType::Tv
                    };
                    results.push(map_item(item, media_type));
                }
            }
        }

        // Sort by vote_average / popularity
        results.sort_by(|a, b| {
            b.vote_average
                .unwrap_or(0.0)
                .partial_cmp(&a.vote_average.unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(results)
    }

    pub async fn fetch_tv_seasons(&self, tv_id: i64) -> Result<Vec<TvSeason>> {
        let url = format!("{}/tv/{}?api_key={}", BASE_URL, tv_id, TMDB_API_KEY);
        let res: TvDetailResponse = self
            .client
            .get(&url)
            .send()
            .await?
            .json()
            .await
            .context("Failed to parse TV detail")?;

        let seasons = res
            .seasons
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.season_number >= 0)
            .map(|s| TvSeason {
                season_number: s.season_number,
                name: s.name,
                episode_count: s.episode_count,
                overview: s.overview,
                poster_path: s.poster_path,
            })
            .collect();

        Ok(seasons)
    }

    pub async fn fetch_season_episodes(
        &self,
        tv_id: i64,
        season_number: i32,
    ) -> Result<Vec<TvEpisode>> {
        let url = format!(
            "{}/tv/{}/season/{}?api_key={}",
            BASE_URL, tv_id, season_number, TMDB_API_KEY
        );
        let res: SeasonDetailResponse = self
            .client
            .get(&url)
            .send()
            .await?
            .json()
            .await
            .context("Failed to parse season episodes")?;

        let episodes = res
            .episodes
            .into_iter()
            .map(|e| TvEpisode {
                episode_number: e.episode_number,
                season_number: e.season_number,
                name: e.name,
                overview: e.overview,
                still_path: e.still_path,
                vote_average: e.vote_average,
                air_date: e.air_date,
            })
            .collect();

        Ok(episodes)
    }
}

fn map_item(raw: TmdbMediaItemResponse, default_type: MediaType) -> MediaItem {
    let title = raw
        .title
        .or(raw.name)
        .unwrap_or_else(|| "Unknown Title".to_string());
    let release_date = raw.release_date.or(raw.first_air_date);

    let media_type = match raw.media_type.as_deref() {
        Some("movie") => MediaType::Movie,
        Some("tv") => {
            if raw
                .genre_ids
                .as_ref()
                .map(|g| g.contains(&16u64))
                .unwrap_or(false)
            {
                MediaType::Anime
            } else {
                MediaType::Tv
            }
        }
        _ => default_type,
    };

    MediaItem {
        id: raw.id,
        title,
        original_title: raw.original_title,
        overview: raw.overview,
        poster_path: raw.poster_path,
        backdrop_path: raw.backdrop_path,
        media_type,
        release_date,
        vote_average: raw.vote_average,
        vote_count: raw.vote_count,
        genre_ids: raw.genre_ids,
        stream_url: None,
    }
}

mod urlencoding {
    pub fn encode(s: &str) -> String {
        s.chars()
            .map(|c| match c {
                'a'..='z' | 'A'..='Z' | '0'..='9' | '-' | '_' | '.' | '~' => c.to_string(),
                ' ' => "+".to_string(),
                _ => format!("%{:02X}", c as u32),
            })
            .collect()
    }
}
