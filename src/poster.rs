use image::DynamicImage;
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::collections::HashMap;

const TMDB_IMG_BASE: &str = "https://image.tmdb.org/t/p/w500";

pub struct PosterManager {
    pub picker: Picker,
    pub cache: HashMap<String, StatefulProtocol>,
}

impl PosterManager {
    pub fn new() -> Self {
        // Query stdio for native graphics protocol (Kitty, iTerm2, Sixel) before raw mode
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        Self {
            picker,
            cache: HashMap::new(),
        }
    }

    pub fn get_mut(&mut self, poster_path: &str) -> Option<&mut StatefulProtocol> {
        self.cache.get_mut(poster_path)
    }

    pub fn insert_img(&mut self, poster_path: String, img: DynamicImage) {
        let protocol = self.picker.new_resize_protocol(img);
        self.cache.insert(poster_path, protocol);
    }
}

pub async fn fetch_poster_image(poster_path: String) -> anyhow::Result<(String, DynamicImage)> {
    let url = format!("{}{}", TMDB_IMG_BASE, poster_path);
    let bytes = reqwest::get(&url).await?.bytes().await?;
    let img = image::load_from_memory(&bytes)?;
    Ok((poster_path, img))
}
