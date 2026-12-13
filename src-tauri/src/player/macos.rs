#[cfg(target_os = "macos")]
use super::*;
#[cfg(target_os = "macos")]
use core_foundation::base::TCFType;
#[cfg(target_os = "macos")]
use core_foundation::string::CFString;
#[cfg(target_os = "macos")]
use objc::runtime::{Class, Object};
#[cfg(target_os = "macos")]
use objc::{msg_send, sel, sel_impl};
#[cfg(target_os = "macos")]
use std::time::Duration;
#[cfg(target_os = "macos")]
use tokio::sync::Mutex as TokioMutex;

#[cfg(target_os = "macos")]
pub struct MacosNowPlayingPlayer {
    tx: broadcast::Sender<PlayerEvent>,
    last_track: Arc<TokioMutex<Option<TrackInfo>>>,
}

#[cfg(target_os = "macos")]
impl MacosNowPlayingPlayer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let (tx, _rx) = broadcast::channel(32);
        let last_track = Arc::new(TokioMutex::new(None));

        let player = Self { tx, last_track: last_track.clone() };
        player.start_monitoring();

        Ok(player)
    }

    fn start_monitoring(&self) {
        let tx = self.tx.clone();
        let last_track = self.last_track.clone();

        std::thread::spawn(move || {
            loop {
                if let Err(e) = check_now_playing(&tx, &last_track) {
                    eprintln!("NowPlaying error: {}", e);
                }
                std::thread::sleep(Duration::from_secs(1));
            }
        });
    }
}

#[cfg(target_os = "macos")]
fn check_now_playing(
    tx: &broadcast::Sender<PlayerEvent>,
    last_track: &Arc<TokioMutex<Option<TrackInfo>>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    unsafe {
        let script = r#"
            tell application "System Events"
                set playerState to ""
                set trackName to ""
                set artistName to ""
                set albumName to ""
                set trackDuration to 0
                set playerPosition to 0

                if exists process "Spotify" then
                    tell application "Spotify"
                        set playerState to player state as string
                        set trackName to name of current track
                        set artistName to artist of current track
                        set albumName to album of current track
                        set trackDuration to duration of current track
                        set playerPosition to player position
                    end tell
                else if exists process "Music" then
                    tell application "Music"
                        set playerState to player state as string
                        set trackName to name of current track
                        set artistName to artist of current track
                        set albumName to album of current track
                        set trackDuration to duration of current track
                        set playerPosition to player position
                    end tell
                end if

                return {playerState, trackName, artistName, albumName, trackDuration, playerPosition}
            end tell
        "#;

        let output = std::process::Command::new("osascript")
            .arg("-e")
            .arg(script)
            .output()?;

        let result = String::from_utf8_lossy(&output.stdout);
        let parts: Vec<&str> = result.trim().split(", ").collect();

        if parts.len() >= 6 {
            let player_state = parts[0].trim();
            let title = parts[1].trim().trim_matches('"');
            let artist = parts[2].trim().trim_matches('"');
            let album = parts[3].trim().trim_matches('"');
            let duration: f64 = parts[4].trim().parse().unwrap_or(0.0);
            let position: f64 = parts[5].trim().parse().unwrap_or(0.0);

            let is_playing = player_state == "playing";

            let track = TrackInfo {
                title: title.to_string(),
                artist: artist.to_string(),
                album: if album.is_empty() { None } else { Some(album.to_string()) },
                artwork_url: None,
                duration: (duration * 1000.0) as u64,
                position: (position * 1000.0) as u64,
                is_playing,
                source: "macos".to_string(),
                track_id: None,
            };

            let mut last = last_track.blocking_lock();
            let changed = match last.as_ref() {
                Some(last_track) => last_track.title != track.title || last_track.artist != track.artist,
                None => true,
            };

            if changed {
                *last = Some(track.clone());
                let _ = tx.send(PlayerEvent::TrackChanged(Some(track)));
            } else if last.as_ref().map(|t| t.is_playing) != Some(is_playing) {
                let _ = tx.send(PlayerEvent::PlaybackChanged(is_playing));
                if let Some(ref mut t) = *last {
                    t.is_playing = is_playing;
                }
            } else if (position * 1000.0) as u64 != last.as_ref().map(|t| t.position).unwrap_or(0) {
                let _ = tx.send(PlayerEvent::PositionChanged((position * 1000.0) as u64));
                if let Some(ref mut t) = *last {
                    t.position = (position * 1000.0) as u64;
                }
            }
        }
    }

    Ok(())
}

#[cfg(target_os = "macos")]
#[async_trait]
impl PlayerBackend for MacosNowPlayingPlayer {
    async fn get_current_track(&self) -> Result<Option<TrackInfo>, Box<dyn std::error::Error + Send + Sync>> {
        Ok(self.last_track.lock().await.clone())
    }

    async fn toggle_play_pause(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let script = r#"
            tell application "System Events"
                if exists process "Spotify" then
                    tell application "Spotify" to playpause
                else if exists process "Music" then
                    tell application "Music" to playpause
                end if
            end tell
        "#;
        std::process::Command::new("osascript").arg("-e").arg(script).output()?;
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<PlayerEvent> {
        self.tx.subscribe()
    }

    fn name(&self) -> &'static str {
        "macOS NowPlaying"
    }
}