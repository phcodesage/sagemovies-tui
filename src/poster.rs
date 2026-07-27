use image::DynamicImage;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::collections::HashMap;

const TMDB_IMG_BASE: &str = "https://image.tmdb.org/t/p/w500";

pub struct PosterData {
    pub protocol: Option<StatefulProtocol>,
    pub high_res_halfblocks: Vec<Line<'static>>,
}

pub struct PosterManager {
    pub picker: Picker,
    pub cache: HashMap<String, PosterData>,
}

impl PosterManager {
    pub fn new() -> Self {
        let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
        Self {
            picker,
            cache: HashMap::new(),
        }
    }

    pub fn get_mut(&mut self, poster_path: &str) -> Option<&mut PosterData> {
        self.cache.get_mut(poster_path)
    }

    pub fn insert_img(&mut self, poster_path: String, img: DynamicImage) {
        let protocol = self.picker.new_resize_protocol(img.clone());
        let high_res_halfblocks = render_high_res_halfblocks(&img, 64, 60);

        self.cache.insert(
            poster_path,
            PosterData {
                protocol: Some(protocol),
                high_res_halfblocks,
            },
        );
    }
}

pub async fn fetch_poster_image(poster_path: String) -> anyhow::Result<(String, DynamicImage)> {
    let url = format!("{}{}", TMDB_IMG_BASE, poster_path);
    let bytes = reqwest::get(&url).await?.bytes().await?;
    let img = image::load_from_memory(&bytes)?;
    Ok((poster_path, img))
}

fn render_high_res_halfblocks(img: &DynamicImage, target_width: u32, target_lines: u32) -> Vec<Line<'static>> {
    let aspect_ratio = img.height() as f32 / img.width() as f32;
    let pixel_width = target_width.max(30).min(80);
    let pixel_height = ((pixel_width as f32 * aspect_ratio).round() as u32).max(30).min(100);

    // Lanczos3 resampler produces sharp edges and readable poster text
    let resized = img.resize_exact(pixel_width, pixel_height, image::imageops::FilterType::Lanczos3);
    let rgba = resized.to_rgba8();

    let mut lines = Vec::new();

    for y in (0..pixel_height).step_by(2) {
        let mut spans = Vec::new();
        for x in 0..pixel_width {
            let top_pixel = rgba.get_pixel(x, y);
            let bottom_pixel = if y + 1 < pixel_height {
                rgba.get_pixel(x, y + 1)
            } else {
                top_pixel
            };

            let fg = Color::Rgb(top_pixel[0], top_pixel[1], top_pixel[2]);
            let bg = Color::Rgb(bottom_pixel[0], bottom_pixel[1], bottom_pixel[2]);

            spans.push(Span::styled("▀", Style::default().fg(fg).bg(bg)));
        }
        lines.push(Line::from(spans));
    }

    lines
}
