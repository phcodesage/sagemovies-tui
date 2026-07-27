
use ratatui::layout::Rect;
use std::collections::HashMap;
use std::fs;
use std::io::Write;

const TMDB_IMG_BASE: &str = "https://image.tmdb.org/t/p/w500";

pub struct PosterData {
    pub raw_png_bytes: Vec<u8>,
    pub local_file_path: Option<String>,

}

pub struct PosterManager {
    pub cache: HashMap<String, PosterData>,

}

impl PosterManager {
    pub fn new() -> Self {
        Self {
            cache: HashMap::new(),
        }
    }

    pub fn get(&self, poster_path: &str) -> Option<&PosterData> {
        self.cache.get(poster_path)
    }

    pub fn insert(&mut self, poster_path: String, raw_png_bytes: Vec<u8>, local_file_path: Option<String>) {
        self.cache.insert(
            poster_path,
            PosterData {
                raw_png_bytes,
                local_file_path,
            },
        );
    }
}

pub async fn fetch_poster_image(poster_path: String) -> anyhow::Result<(String, Vec<u8>, Option<String>)> {
    let url = format!("{}{}", TMDB_IMG_BASE, poster_path);
    let bytes = reqwest::get(&url).await?.bytes().await?;
    let raw_bytes = bytes.to_vec();

    // Re-encode as PNG for reliable iTerm2 protocol rendering
    let img = image::load_from_memory(&raw_bytes)?;
    let mut png_bytes = Vec::new();
    let mut cursor = std::io::Cursor::new(&mut png_bytes);
    img.write_to(&mut cursor, image::ImageFormat::Png)?;

    let local_file_path = save_poster_to_disk(&poster_path, &raw_bytes).ok();

    Ok((poster_path, png_bytes, local_file_path))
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

/// Render a poster image directly in the terminal using iTerm2 inline image protocol.
/// This writes the image as actual pixels — no halfblocks, no approximation.
/// Works on iTerm2, WezTerm, Ghostty, VSCode terminal, Hyper, and many more.
pub fn render_inline_image(
    stdout: &mut impl Write,
    area: Rect,
    image_bytes: &[u8],
) -> std::io::Result<()> {
    use base64::Engine;

    if area.width == 0 || area.height == 0 || image_bytes.is_empty() {
        return Ok(());
    }

    let encoded = base64::engine::general_purpose::STANDARD.encode(image_bytes);

    // Move cursor to the poster area top-left corner
    write!(stdout, "\x1b[{};{}H", area.y + 1, area.x + 1)?;

    // Write iTerm2 inline image protocol escape sequence
    // width/height in character cells so the terminal scales it to fit
    write!(
        stdout,
        "\x1b]1337;File=inline=1;width={}ch;height={}ch;preserveAspectRatio=1:{}\x07",
        area.width,
        area.height,
        encoded
    )?;

    stdout.flush()?;
    Ok(())
}
