use super::*;
use dbus::arg::messageitem::MessageItem;
use std::thread;
use tokio::sync::Mutex as TokioMutex;

pub struct LinuxMprisPlayer {
    tx: broadcast::Sender<PlayerEvent>,
    last_track: Arc<TokioMutex<Option<TrackInfo>>>,
}

impl LinuxMprisPlayer {
    pub fn new() -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        let (tx, _rx) = broadcast::channel(32);
        let last_track = Arc::new(TokioMutex::new(None));

        let player = Self {
            tx,
            last_track: last_track.clone(),
        };

        player.start_monitoring();
        Ok(player)
    }

    fn start_monitoring(&self) {
        let tx = self.tx.clone();
        let last_track = self.last_track.clone();

        thread::spawn(move || {
            let mut interval = std::time::Instant::now();
            loop {
                if interval.elapsed() > Duration::from_secs(1) {
                    interval = std::time::Instant::now();
                    if let Err(e) = check_players(&tx, &last_track) {
                        eprintln!("MPRIS check error: {}", e);
                    }
                }
                thread::sleep(Duration::from_millis(500));
            }
        });
    }
}

fn check_players(
    tx: &broadcast::Sender<PlayerEvent>,
    last_track: &Arc<TokioMutex<Option<TrackInfo>>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let conn = Connection::new_session()?;
    let reply = conn.send_with_reply_and_block(
        Message::new_method_call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ListNames")?,
        Duration::from_secs(2),
    )?;

    let names: Vec<String> = reply.read1()?;
    let players: Vec<String> = names
        .into_iter()
        .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
        .collect();

    eprintln!("MPRIS: Found players: {:?}", players);

    let mut best_player = None;
    for player in &players {
        if player.contains("spotify") {
            best_player = Some(player.clone());
            break;
        }
    }
    if best_player.is_none() {
        best_player = players.first().cloned();
    }

    eprintln!("MPRIS: Best player: {:?}", best_player);

    if let Some(player_name) = best_player {
        get_player_info(&conn, &player_name, tx, last_track)?;
    } else {
        let mut last = last_track.blocking_lock();
        if last.is_some() {
            *last = None;
            let _ = tx.send(PlayerEvent::TrackChanged(None));
        }
    }

    Ok(())
}

fn get_player_info(
    conn: &Connection,
    player_name: &str,
    tx: &broadcast::Sender<PlayerEvent>,
    last_track: &Arc<TokioMutex<Option<TrackInfo>>>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    eprintln!("MPRIS: Getting player info for {}", player_name);
    // Get PlaybackStatus
    let status_reply = conn.send_with_reply_and_block(
        Message::new_method_call(player_name, "/org/mpris/MediaPlayer2", "org.freedesktop.DBus.Properties", "Get")?
            .append2("org.mpris.MediaPlayer2.Player", "PlaybackStatus"),
        Duration::from_secs(2),
    )?;
    let status_items = status_reply.get_items();
    let is_playing = status_items.iter().find_map(|item| match item {
        MessageItem::Str(s) => Some(s == "Playing"),
        MessageItem::Variant(inner) => match inner.as_ref() {
            MessageItem::Str(s) => Some(s == "Playing"),
            _ => None,
        },
        _ => None,
    }).unwrap_or(false);

    // Get Metadata
    let meta_reply = conn.send_with_reply_and_block(
        Message::new_method_call(player_name, "/org/mpris/MediaPlayer2", "org.freedesktop.DBus.Properties", "Get")?
            .append2("org.mpris.MediaPlayer2.Player", "Metadata"),
        Duration::from_secs(2),
    )?;
    let meta_items = meta_reply.get_items();

    // The response is a variant containing a dict
    let metadata = meta_items.first().and_then(|item| match item {
        MessageItem::Variant(inner) => Some(inner.as_ref()),
        _ => None,
    }).ok_or("Invalid Metadata response")?;

    let metadata_map = match metadata {
        MessageItem::Dict(dict) => dict,
        _ => return Err("Invalid Metadata format".into()),
    };

    // Helper to find a value in the dict by key
    let find_value = |key: &str| -> Option<&MessageItem> {
        metadata_map.iter().find(|(k, _)| match k {
            MessageItem::Str(s) => s == key,
            _ => false,
        }).map(|(_, v)| v)
    };

    let title = find_value("xesam:title")
        .and_then(|v| match v {
            MessageItem::Str(s) => Some(s.clone()),
            MessageItem::Variant(inner) => match inner.as_ref() {
                MessageItem::Str(s) => Some(s.clone()),
                _ => None,
            },
            _ => None,
        })
        .unwrap_or_default();

    let artist = find_value("xesam:artist")
        .and_then(|v| match v {
            MessageItem::Array(arr) => arr.iter().find_map(|item| match item {
                MessageItem::Str(s) => Some(s.clone()),
                MessageItem::Variant(inner) => match inner.as_ref() {
                    MessageItem::Str(s) => Some(s.clone()),
                    _ => None,
                },
                _ => None,
            }),
            MessageItem::Variant(inner) => match inner.as_ref() {
                MessageItem::Array(arr) => arr.iter().find_map(|item| match item {
                    MessageItem::Str(s) => Some(s.clone()),
                    MessageItem::Variant(inner) => match inner.as_ref() {
                        MessageItem::Str(s) => Some(s.clone()),
                        _ => None,
                    },
                    _ => None,
                }),
                _ => None,
            },
            _ => None,
        })
        .unwrap_or_default();

    let album = find_value("xesam:album")
        .and_then(|v| match v {
            MessageItem::Str(s) => Some(s.clone()),
            MessageItem::Variant(inner) => match inner.as_ref() {
                MessageItem::Str(s) => Some(s.clone()),
                _ => None,
            },
            _ => None,
        });

    let artwork_url = find_value("mpris:artUrl")
        .and_then(|v| match v {
            MessageItem::Str(s) => Some(s.clone()),
            MessageItem::Variant(inner) => match inner.as_ref() {
                MessageItem::Str(s) => Some(s.clone()),
                _ => None,
            },
            _ => None,
        });

    let duration = find_value("mpris:length")
        .and_then(|v| match v {
            MessageItem::Int64(d) => Some(*d),
            MessageItem::UInt64(d) => Some(*d as i64),
            MessageItem::Variant(inner) => match inner.as_ref() {
                MessageItem::Int64(d) => Some(*d),
                MessageItem::UInt64(d) => Some(*d as i64),
                _ => None,
            },
            _ => None,
        })
        .map(|d| (d / 1000) as u64)
        .unwrap_or(0);

    // Get Position
    let pos_reply = conn.send_with_reply_and_block(
        Message::new_method_call(player_name, "/org/mpris/MediaPlayer2", "org.freedesktop.DBus.Properties", "Get")?
            .append2("org.mpris.MediaPlayer2.Player", "Position"),
        Duration::from_secs(2),
    )?;
    let pos_items = pos_reply.get_items();
    let position = pos_items.iter().find_map(|item| match item {
        MessageItem::Int64(p) => Some(*p),
        MessageItem::UInt64(p) => Some(*p as i64),
        MessageItem::Variant(inner) => match inner.as_ref() {
            MessageItem::Int64(p) => Some(*p),
            MessageItem::UInt64(p) => Some(*p as i64),
            _ => None,
        },
        _ => None,
    }).unwrap_or(0);
    let position = (position / 1000) as u64;

    let track_id = find_value("xesam:url")
        .and_then(|v| match v {
            MessageItem::Str(s) => Some(s.clone()),
            MessageItem::Variant(inner) => match inner.as_ref() {
                MessageItem::Str(s) => Some(s.clone()),
                _ => None,
            },
            _ => None,
        })
        .and_then(|url| {
            if url.contains("spotify:track:") {
                Some(url.split("spotify:track:").nth(1)?.split('?').next()?.to_string())
            } else if url.contains("open.spotify.com/track/") {
                Some(url.split("open.spotify.com/track/").nth(1)?.split('?').next()?.to_string())
            } else {
                None
            }
        });

    let track = TrackInfo {
        title,
        artist,
        album,
        artwork_url,
        duration,
        position,
        is_playing,
        source: if player_name.contains("spotify") { "spotify" } else { "mpris" }.to_string(),
        track_id,
    };

    eprintln!("MPRIS: Track info: title={}, artist={}, playing={}, track_id={:?}", track.title, track.artist, track.is_playing, track.track_id);

    let mut last = last_track.blocking_lock();
    let changed = match last.as_ref() {
        Some(last_track) => last_track.track_id != track.track_id || last_track.title != track.title,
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

    Ok(())
}

#[async_trait]
impl PlayerBackend for LinuxMprisPlayer {
    async fn get_current_track(&self) -> Result<Option<TrackInfo>, Box<dyn std::error::Error + Send + Sync>> {
        Ok(self.last_track.lock().await.clone())
    }

    async fn toggle_play_pause(&self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let conn = Connection::new_session()?;
        let reply = conn.send_with_reply_and_block(
            Message::new_method_call("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "ListNames")?,
            Duration::from_secs(2),
        )?;
        let names: Vec<String> = reply.read1()?;
        let players: Vec<String> = names
            .into_iter()
            .filter(|n| n.starts_with("org.mpris.MediaPlayer2."))
            .collect();

        for player in players {
            let _ = conn.send_with_reply_and_block(
                Message::new_method_call(&player, "/org/mpris/MediaPlayer2", "org.mpris.MediaPlayer2.Player", "PlayPause")?,
                Duration::from_secs(2),
            );
        }
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<PlayerEvent> {
        self.tx.subscribe()
    }

    fn name(&self) -> &'static str {
        "MPRIS"
    }
}