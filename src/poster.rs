use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use std::collections::HashMap;

// Use higher resolution image source for crisp details
const TMDB_IMG_BASE: &str = "https://image.tmdb.org/t/p/w500";

#[derive(Clone, Default)]
pub struct PosterCache {
    pub cache: HashMap<String, Vec<Line<'static>>>,
}

impl PosterCache {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    pub fn get(&self, poster_path: &str) -> Option<&Vec<Line<'static>>> {
        self.cache.get(poster_path)
    }

    pub fn insert(&mut self, poster_path: String, lines: Vec<Line<'static>>) {
        self.cache.insert(poster_path, lines);
    }
}

pub async fn fetch_and_render_poster(poster_path: String, target_width: u32, target_lines: u32) -> anyhow::Result<Vec<Line<'static>>> {
    let url = format!("{}{}", TMDB_IMG_BASE, poster_path);
    let bytes = reqwest::get(&url).await?.bytes().await?;

    let img = image::load_from_memory(&bytes)?;
    
    // Each half-block character represents 1 column by 2 rows of pixels
    let pixel_width = target_width.max(30).min(90);
    let pixel_height = (target_lines * 2).max(30).min(90);

    // Lanczos3 produces the sharpest text and high-frequency details on posters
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

    Ok(lines)
}

pub fn generate_ascii_fallback_poster(title: &str, year: &str) -> Vec<Line<'static>> {
    vec![
        Line::from(Span::styled(" ┌────────────────────────────────┐ ", Style::default().fg(Color::Cyan))),
        Line::from(Span::styled(" │          🎬 POSTER             │ ", Style::default().fg(Color::Cyan))),
        Line::from(Span::styled(" ├────────────────────────────────┤ ", Style::default().fg(Color::Cyan))),
        Line::from(Span::styled(format!(" │ {:^30} │ ", truncate_str(title, 30)), Style::default().fg(Color::Yellow))),
        Line::from(Span::styled(format!(" │ {:^30} │ ", year), Style::default().fg(Color::LightGreen))),
        Line::from(Span::styled(" └────────────────────────────────┘ ", Style::default().fg(Color::Cyan))),
    ]
}

fn truncate_str(s: &str, max_len: usize) -> String {
    if s.len() > max_len {
        format!("{}...", &s[..max_len - 3])
    } else {
        s.to_string()
    }
}
