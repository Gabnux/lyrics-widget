use async_trait::async_trait;
use dbus::blocking::Connection;
use dbus::blocking::BlockingSender;
use dbus::Message;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, Mutex};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "macos")]
mod macos;
mod fallback;

#[cfg(target_os = "linux")]
use crate::player::linux::LinuxMprisPlayer;
#[cfg(target_os = "windows")]
use crate::player::windows::WindowsMediaPlayer;
#[cfg(target_os = "macos")]
use crate::player::macos::MacosNowPlayingPlayer;
use crate::player::fallback::FallbackPlayer;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackInfo {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub artwork_url: Option<String>,
    pub duration: u64,
    pub position: u64,
    pub is_playing: bool,
    pub source: String,
    pub track_id: Option<String>,
}

#[derive(Debug, Clone)]
pub enum PlayerEvent {
    TrackChanged(Option<TrackInfo>),
    PlaybackChanged(bool),
    PositionChanged(u64),
}

#[async_trait]
pub trait PlayerBackend: Send + Sync {
    async fn get_current_track(&self) -> Result<Option<TrackInfo>, Box<dyn std::error::Error + Send + Sync>>;
    async fn toggle_play_pause(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
    fn subscribe(&self) -> broadcast::Receiver<PlayerEvent>;
    fn name(&self) -> &'static str;
}

#[derive(Clone)]
pub enum PlayerBackendKind {
    #[cfg(target_os = "linux")]
    Mpris(Arc<Mutex<LinuxMprisPlayer>>),
    #[cfg(target_os = "windows")]
    Windows(Arc<Mutex<WindowsMediaPlayer>>),
    #[cfg(target_os = "macos")]
    Macos(Arc<Mutex<MacosNowPlayingPlayer>>),
    Fallback(Arc<Mutex<FallbackPlayer>>),
}

impl PlayerBackendKind {
    pub async fn get_current_track(&self) -> Result<Option<TrackInfo>, Box<dyn std::error::Error + Send + Sync>> {
        match self {
            #[cfg(target_os = "linux")]
            PlayerBackendKind::Mpris(p) => p.lock().await.get_current_track().await,
            #[cfg(target_os = "windows")]
            PlayerBackendKind::Windows(p) => p.lock().await.get_current_track().await,
            #[cfg(target_os = "macos")]
            PlayerBackendKind::Macos(p) => p.lock().await.get_current_track().await,
            PlayerBackendKind::Fallback(p) => p.lock().await.get_current_track().await,
        }
    }

    pub async fn toggle_play_pause(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        match self {
            #[cfg(target_os = "linux")]
            PlayerBackendKind::Mpris(p) => p.lock().await.toggle_play_pause().await,
            #[cfg(target_os = "windows")]
            PlayerBackendKind::Windows(p) => p.lock().await.toggle_play_pause().await,
            #[cfg(target_os = "macos")]
            PlayerBackendKind::Macos(p) => p.lock().await.toggle_play_pause().await,
            PlayerBackendKind::Fallback(p) => p.lock().await.toggle_play_pause().await,
        }
    }

    pub async fn subscribe(&self) -> broadcast::Receiver<PlayerEvent> {
        match self {
            #[cfg(target_os = "linux")]
            PlayerBackendKind::Mpris(p) => p.lock().await.subscribe(),
            #[cfg(target_os = "windows")]
            PlayerBackendKind::Windows(p) => p.lock().await.subscribe(),
            #[cfg(target_os = "macos")]
            PlayerBackendKind::Macos(p) => p.lock().await.subscribe(),
            PlayerBackendKind::Fallback(p) => p.lock().await.subscribe(),
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            #[cfg(target_os = "linux")]
            PlayerBackendKind::Mpris(_) => "MPRIS",
            #[cfg(target_os = "windows")]
            PlayerBackendKind::Windows(_) => "Windows Media Session",
            #[cfg(target_os = "macos")]
            PlayerBackendKind::Macos(_) => "macOS NowPlaying",
            PlayerBackendKind::Fallback(_) => "Fallback",
        }
    }
}

pub fn create_backend() -> Result<PlayerBackendKind, Box<dyn std::error::Error + Send + Sync>> {
    #[cfg(target_os = "linux")]
    {
        return Ok(PlayerBackendKind::Mpris(Arc::new(Mutex::new(LinuxMprisPlayer::new()?))));
    }
    #[cfg(target_os = "windows")]
    {
        return Ok(PlayerBackendKind::Windows(Arc::new(Mutex::new(WindowsMediaPlayer::new()?))));
    }
    #[cfg(target_os = "macos")]
    {
        return Ok(PlayerBackendKind::Macos(Arc::new(Mutex::new(MacosNowPlayingPlayer::new()?))));
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        return Ok(PlayerBackendKind::Fallback(Arc::new(Mutex::new(FallbackPlayer::new()))));
    }
}