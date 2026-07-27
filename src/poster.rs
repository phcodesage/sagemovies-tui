use image::DynamicImage;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui_image::{picker::Picker, protocol::StatefulProtocol};
use std::collections::HashMap;
use std::fs;

const TMDB_IMG_BASE: &str = "https://image.tmdb.org/t/p/original";

pub struct PosterData {
    pub protocol: Option<StatefulProtocol>,
    pub high_res_halfblocks: Vec<Line<'static>>,
    pub local_file_path: Option<String>,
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

    pub fn insert_img(&mut self, poster_path: String, img: DynamicImage, local_file_path: Option<String>) {
        let protocol = self.picker.new_resize_protocol(img.clone());
        let high_res_halfblocks = render_high_res_halfblocks(&img, 64, 60);

        self.cache.insert(
            poster_path,
            PosterData {
                protocol: Some(protocol),
                high_res_halfblocks,
                local_file_path,
            },
        );
    }
}

pub async fn fetch_poster_image(poster_path: String) -> anyhow::Result<(String, DynamicImage, Option<String>)> {
    let url = format!("{}{}", TMDB_IMG_BASE, poster_path);
    let bytes = reqwest::get(&url).await?.bytes().await?;

    let local_file_path = save_poster_to_disk(&poster_path, &bytes).ok();
    let img = image::load_from_memory(&bytes)?;

    Ok((poster_path, img, local_file_path))
}

fn save_poster_to_disk(poster_path: &str, bytes: &[u8]) -> std::io::Result<String> {
    let mut temp_dir = std::env::temp_dir();
    temp_dir.push("sagemovies_posters");
    fs::create_dir_all(&temp_dir)?;

    let clean_filename = poster_path.trim_start_matches('/');
    let target_file = temp_dir.join(clean_filename);

    fs::write(&target_file, bytes)?;
    Ok(target_file.to_string_lossy().to_string())
}

pub fn open_original_hd_picture(local_path: &str) {
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("qlmanage")
            .arg("-p")
            .arg(local_path)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }

    #[cfg(not(target_os = "macos"))]
    {
        let _ = open::that(local_path);
    }
}

fn render_high_res_halfblocks(img: &DynamicImage, target_width: u32, _target_lines: u32) -> Vec<Line<'static>> {
    let aspect_ratio = img.height() as f32 / img.width() as f32;
    let pixel_width = target_width.max(30).min(80);
    let pixel_height = ((pixel_width as f32 * aspect_ratio).round() as u32).max(30).min(100);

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
