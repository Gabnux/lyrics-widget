#[cfg(target_os = "windows")]
use super::*;
#[cfg(target_os = "windows")]
use windows::Win32::Media::Control::{
    GlobalSystemMediaTransportControlsSessionManager,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus,
};
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::*;
#[cfg(target_os = "windows")]
use windows::Win32::System::WinRT::*;
#[cfg(target_os = "windows")]
use std::time::Duration;
#[cfg(target_os = "windows")]
use tokio::sync::Mutex as TokioMutex;

#[cfg(target_os = "windows")]
pub struct WindowsMediaPlayer {
    tx: broadcast::Sender<PlayerEvent>,
    last_track: Arc<TokioMutex<Option<TrackInfo>>>,
}

#[cfg(target_os = "windows")]
impl WindowsMediaPlayer {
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
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();

            runtime.block_on(async {
                loop {
                    if let Err(e) = check_sessions(&tx, &last_track).await {
                        eprintln!("Windows media session error: {}", e);
                    }
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            });
        });
    }
}

#[cfg(target_os = "windows")]
async fn check_sessions(
    tx: &broadcast::Sender<PlayerEvent>,
    last_track: &Arc<TokioMutex<Option<TrackInfo>>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.await?;
    let sessions = manager.GetSessions()?;

    let mut best_session = None;
    for i in 0..sessions.Size()? {
        let session = sessions.GetAt(i)?;
        let source = session.SourceAppUserModelId()?.to_string();
        if source.contains("Spotify") || source.contains("spotify") {
            best_session = Some(session);
            break;
        }
        if best_session.is_none() {
            best_session = Some(session);
        }
    }

    if let Some(session) = best_session {
        let media = session.TryGetMediaPropertiesAsync()?.await?;
        let playback = session.GetPlaybackInfo()?;

        let title = media.Title()?.to_string();
        let artist = media.Artist()?.to_string();
        let album = media.AlbumTitle()?.to_string();
        let duration = media.Duration()?.Duration().0 as u64 / 10000;

        let is_playing = matches!(
            playback.PlaybackStatus()?,
            GlobalSystemMediaTransportControlsSessionPlaybackStatus::Playing
        );

        let timeline = session.GetTimelineProperties()?;
        let position = timeline.Position().Duration().0 as u64 / 10000;

        let artwork_url = if let Ok(thumbnail) = media.Thumbnail() {
            if let Ok(stream) = thumbnail.OpenReadAsync()?.await {
                let size = stream.Size()? as usize;
                let mut buffer = vec![0u8; size];
                stream.ReadAsync(&mut buffer)?.await?;
                let b64 = base64::encode(&buffer);
                Some(format!("data:image/png;base64,{}", b64))
            } else {
                None
            }
        } else {
            None
        };

        let track = TrackInfo {
            title,
            artist,
            album: if album.is_empty() { None } else { Some(album) },
            artwork_url,
            duration,
            position,
            is_playing,
            source: "windows".to_string(),
            track_id: None,
        };

        let mut last = last_track.lock().await;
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
        } else if position != last.as_ref().map(|t| t.position).unwrap_or(0) {
            let _ = tx.send(PlayerEvent::PositionChanged(position));
            if let Some(ref mut t) = *last {
                t.position = position;
            }
        }
    } else {
        let mut last = last_track.lock().await;
        if last.is_some() {
            *last = None;
            let _ = tx.send(PlayerEvent::TrackChanged(None));
        }
    }

    Ok(())
}

#[cfg(target_os = "windows")]
#[async_trait]
impl PlayerBackend for WindowsMediaPlayer {
    async fn get_current_track(&self) -> Result<Option<TrackInfo>, Box<dyn std::error::Error + Send + Sync>> {
        Ok(self.last_track.lock().await.clone())
    }

    async fn toggle_play_pause(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let manager = GlobalSystemMediaTransportControlsSessionManager::RequestAsync()?.await?;
        let sessions = manager.GetSessions()?;

        for i in 0..sessions.Size()? {
            let session = sessions.GetAt(i)?;
            let _ = session.TryTogglePlayPauseAsync()?;
        }
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<PlayerEvent> {
        self.tx.subscribe()
    }

    fn name(&self) -> &'static str {
        "Windows Media Session"
    }
}