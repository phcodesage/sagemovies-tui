use anyhow::{anyhow, Result};
use std::process::Command;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaPlayer {
    MpvTerminal,
    Vlc,
    Mpv,
    Ffplay,
    Browser,
    Auto,
}

impl std::fmt::Display for MediaPlayer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MediaPlayer::MpvTerminal => write!(f, "MPV Terminal Direct (Inline)"),
            MediaPlayer::Vlc => write!(f, "VLC Media Player"),
            MediaPlayer::Mpv => write!(f, "MPV Window Player"),
            MediaPlayer::Ffplay => write!(f, "FFplay Window"),
            MediaPlayer::Browser => write!(f, "System Web Browser"),
            MediaPlayer::Auto => write!(f, "Auto (Best Available)"),
        }
    }
}

pub struct PlayerLauncher;

impl PlayerLauncher {
    pub fn find_available_players() -> Vec<MediaPlayer> {
        let mut players = Vec::new();

        if Self::has_binary("mpv") {
            players.push(MediaPlayer::MpvTerminal);
            players.push(MediaPlayer::Mpv);
        }
        if Self::has_binary("vlc") || Self::has_binary("/opt/homebrew/bin/vlc") {
            players.push(MediaPlayer::Vlc);
        }
        if Self::has_binary("ffplay") || Self::has_binary("/opt/homebrew/bin/ffplay") {
            players.push(MediaPlayer::Ffplay);
        }
        players.push(MediaPlayer::Browser);

        players
    }

    fn has_binary(bin: &str) -> bool {
        if bin.starts_with('/') {
            return std::path::Path::new(bin).exists();
        }
        Command::new("which")
            .arg(bin)
            .output()
            .map(|out| out.status.success())
            .unwrap_or(false)
    }

    pub fn launch(target_url: &str, preferred_player: &MediaPlayer) -> Result<String> {
        let player = match preferred_player {
            MediaPlayer::Auto => {
                let available = Self::find_available_players();
                available.into_iter().next().unwrap_or(MediaPlayer::Browser)
            }
            p => p.clone(),
        };

        match player {
            MediaPlayer::MpvTerminal => {
                let mut cmd = Command::new("mpv");
                cmd.arg("--vo=tca").arg(target_url);

                cmd.spawn().map_err(|e| anyhow!("Failed to launch MPV Terminal mode: {}", e))?;
                Ok("Playing video directly inside Terminal via MPV (TCA)".to_string())
            }
            MediaPlayer::Vlc => {
                let vlc_path = if std::path::Path::new("/opt/homebrew/bin/vlc").exists() {
                    "/opt/homebrew/bin/vlc"
                } else {
                    "vlc"
                };

                let mut cmd = Command::new(vlc_path);
                cmd.arg("--quiet").arg(target_url);

                cmd.spawn().map_err(|e| anyhow!("Failed to launch VLC: {}", e))?;
                Ok("Launched stream in VLC Media Player".to_string())
            }
            MediaPlayer::Mpv => {
                let mut cmd = Command::new("mpv");
                cmd.arg(target_url);

                cmd.spawn().map_err(|e| anyhow!("Failed to launch MPV: {}", e))?;
                Ok("Launched stream in MPV Window Player".to_string())
            }
            MediaPlayer::Ffplay => {
                let ffplay_path = if std::path::Path::new("/opt/homebrew/bin/ffplay").exists() {
                    "/opt/homebrew/bin/ffplay"
                } else {
                    "ffplay"
                };

                let mut cmd = Command::new(ffplay_path);
                cmd.arg("-autoexit").arg(target_url);

                cmd.spawn().map_err(|e| anyhow!("Failed to launch FFplay: {}", e))?;
                Ok("Launched stream in FFplay".to_string())
            }
            MediaPlayer::Browser => {
                open::that(target_url).map_err(|e| anyhow!("Failed to open browser: {}", e))?;
                Ok("Opened stream embed in web browser".to_string())
            }
            MediaPlayer::Auto => unreachable!(),
        }
    }
}
