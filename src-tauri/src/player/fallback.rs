use super::*;
use tokio::sync::Mutex as TokioMutex;

pub struct FallbackPlayer {
    tx: broadcast::Sender<PlayerEvent>,
    last_track: Arc<TokioMutex<Option<TrackInfo>>>,
}

impl FallbackPlayer {
    pub fn new() -> Self {
        let (tx, _rx) = broadcast::channel(32);
        let last_track = Arc::new(TokioMutex::new(None));
        Self { tx, last_track }
    }
}

#[async_trait]
impl PlayerBackend for FallbackPlayer {
    async fn get_current_track(&self) -> Result<Option<TrackInfo>, Box<dyn std::error::Error + Send + Sync>> {
        Ok(self.last_track.lock().await.clone())
    }

    async fn toggle_play_pause(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<PlayerEvent> {
        self.tx.subscribe()
    }

    fn name(&self) -> &'static str {
        "Fallback"
    }
}