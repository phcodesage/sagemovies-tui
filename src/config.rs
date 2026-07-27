use crate::models::MediaItem;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    pub default_player: Option<String>,
    pub default_server: Option<String>,
    pub watchlist: Vec<MediaItem>,
    pub history: Vec<HistoryItem>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryItem {
    pub item: MediaItem,
    pub timestamp: String,
    pub season: Option<i32>,
    pub episode: Option<i32>,
}

impl AppConfig {
    fn config_path() -> PathBuf {
        if let Some(mut dir) = dirs::config_dir() {
            dir.push("sagemovies");
            let _ = fs::create_dir_all(&dir);
            dir.push("config.json");
            dir
        } else {
            PathBuf::from(".sagemovies_config.json")
        }
    }

    pub fn load() -> Self {
        let path = Self::config_path();
        if path.exists() {
            if let Ok(content) = fs::read_to_string(&path) {
                if let Ok(config) = serde_json::from_str::<AppConfig>(&content) {
                    return config;
                }
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<()> {
        let path = Self::config_path();
        let content = serde_json::to_string_pretty(self)?;
        fs::write(path, content)?;
        Ok(())
    }

    pub fn is_in_watchlist(&self, item_id: i64) -> bool {
        self.watchlist.iter().any(|i| i.id == item_id)
    }

    pub fn toggle_watchlist(&mut self, item: MediaItem) -> bool {
        if let Some(pos) = self.watchlist.iter().position(|i| i.id == item.id) {
            self.watchlist.remove(pos);
            let _ = self.save();
            false
        } else {
            self.watchlist.insert(0, item);
            let _ = self.save();
            true
        }
    }

    pub fn add_history(&mut self, item: MediaItem, season: Option<i32>, episode: Option<i32>) {
        let now = chrono_fallback_now();
        // Remove existing duplicate
        self.history.retain(|h| h.item.id != item.id);
        self.history.insert(
            0,
            HistoryItem {
                item,
                timestamp: now,
                season,
                episode,
            },
        );

        if self.history.len() > 50 {
            self.history.truncate(50);
        }
        let _ = self.save();
    }
}

fn chrono_fallback_now() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let start = SystemTime::now();
    let since_the_epoch = start
        .duration_since(UNIX_EPOCH)
        .expect("Time went backwards");
    format!("Epoch {}", since_the_epoch.as_secs())
}
