use async_trait::async_trait;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use crate::player::TrackInfo;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricsLine {
    pub time: u64,
    pub text: String,
    pub translation: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LyricsData {
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub synced: bool,
    pub lines: Vec<LyricsLine>,
    pub source: String,
    pub fetched_at: u64,
}

#[async_trait]
pub trait LyricsProvider: Send + Sync {
    async fn search(&self, track: &TrackInfo) -> Result<Option<LyricsData>, Box<dyn std::error::Error + Send + Sync>>;
    async fn get_synced_lyrics(&self, track: &TrackInfo) -> Result<Option<LyricsData>, Box<dyn std::error::Error + Send + Sync>> {
        self.search(track).await
    }
    fn name(&self) -> &'static str;
}

pub struct LrcLibProvider {
    client: Client,
}

impl LrcLibProvider {
    pub fn new() -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
        }
    }
}

#[async_trait]
impl LyricsProvider for LrcLibProvider {
    async fn search(&self, track: &TrackInfo) -> Result<Option<LyricsData>, Box<dyn std::error::Error + Send + Sync>> {
        let url = format!(
            "https://lrclib.net/api/get?artist={}&track={}&album={}",
            urlencoding::encode(&track.artist),
            urlencoding::encode(&track.title),
            track.album.as_ref().map(|a| urlencoding::encode(a)).unwrap_or_default()
        );

        let response = self.client.get(&url).send().await?;
        if !response.status().is_success() {
            return Ok(None);
        }

        #[derive(Deserialize)]
        struct LrcLibResponse {
            #[serde(rename = "syncedLyrics")]
            synced_lyrics: Option<String>,
            #[serde(rename = "plainLyrics")]
            plain_lyrics: Option<String>,
            #[serde(rename = "trackName")]
            track_name: String,
            #[serde(rename = "artistName")]
            artist_name: String,
            #[serde(rename = "albumName")]
            album_name: Option<String>,
            duration: Option<u64>,
            #[serde(rename = "instrumental")]
            instrumental: Option<bool>,
        }

        let data: LrcLibResponse = response.json().await?;

        if data.instrumental.unwrap_or(false) {
            return Ok(None);
        }

        let synced_lyrics = data.synced_lyrics.clone();
        let lines = if let Some(ref synced) = synced_lyrics {
            parse_lrc(synced)
        } else if let Some(plain) = data.plain_lyrics {
            plain.lines()
                .filter(|l| !l.trim().is_empty())
                .enumerate()
                .map(|(i, l)| LyricsLine {
                    time: (i as u64) * 3000,
                    text: l.to_string(),
                    translation: None,
                })
                .collect()
        } else {
            return Ok(None);
        };

        Ok(Some(LyricsData {
            track_id: format!("lrclib-{}-{}", track.artist, track.title).to_lowercase().replace(' ', "-"),
            title: data.track_name,
            artist: data.artist_name,
            synced: synced_lyrics.is_some(),
            lines,
            source: "lrclib".to_string(),
            fetched_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }))
    }

    fn name(&self) -> &'static str {
        "LRCLIB"
    }
}

pub struct GeniusProvider {
    client: Client,
    api_token: Option<String>,
}

impl GeniusProvider {
    pub fn new(token: Option<String>) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(15))
                .build()
                .unwrap(),
            api_token: token,
        }
    }

    async fn search_song(&self, track: &TrackInfo) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        let query = format!("{} {}", track.artist, track.title);
        let url = format!(
            "https://api.genius.com/search?q={}",
            urlencoding::encode(&query)
        );

        let mut req = self.client.get(&url);
        if let Some(token) = &self.api_token {
            req = req.bearer_auth(token);
        }

        let response = req.send().await?;
        if !response.status().is_success() {
            return Ok(None);
        }

        #[derive(Deserialize)]
        struct GeniusSearchResponse {
            response: GeniusResponse,
        }

        #[derive(Deserialize)]
        struct GeniusResponse {
            hits: Vec<GeniusHit>,
        }

        #[derive(Deserialize)]
        struct GeniusHit {
            result: GeniusSong,
        }

        #[derive(Deserialize)]
        struct GeniusSong {
            id: u64,
            title: String,
            #[serde(rename = "primary_artist")]
            primary_artist: GeniusArtist,
            url: String,
        }

        #[derive(Deserialize)]
        struct GeniusArtist {
            name: String,
        }

        let data: GeniusSearchResponse = response.json().await?;
        let song_url = data.response.hits.first().map(|h| h.result.url.clone());
        Ok(song_url)
    }

    async fn fetch_lyrics(&self, url: &str) -> Result<Option<String>, Box<dyn std::error::Error + Send + Sync>> {
        let response = self.client.get(url).send().await?;
        if !response.status().is_success() {
            return Ok(None);
        }

        let html = response.text().await?;
        let lyrics = extract_genius_lyrics(&html);
        Ok(lyrics)
    }
}

#[async_trait]
impl LyricsProvider for GeniusProvider {
    async fn search(&self, track: &TrackInfo) -> Result<Option<LyricsData>, Box<dyn std::error::Error + Send + Sync>> {
        let song_url = self.search_song(track).await?;
        let Some(url) = song_url else { return Ok(None); };

        let lyrics_text = self.fetch_lyrics(&url).await?;
        let Some(text) = lyrics_text else { return Ok(None); };

        let lines = text.lines()
            .filter(|l| !l.trim().is_empty())
            .enumerate()
            .map(|(i, l)| LyricsLine {
                time: (i as u64) * 3000,
                text: l.to_string(),
                translation: None,
            })
            .collect();

        Ok(Some(LyricsData {
            track_id: format!("genius-{}-{}", track.artist, track.title).to_lowercase().replace(' ', "-"),
            title: track.title.clone(),
            artist: track.artist.clone(),
            synced: false,
            lines,
            source: "genius".to_string(),
            fetched_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }))
    }

    fn name(&self) -> &'static str {
        "Genius"
    }
}

pub struct MusixmatchProvider {
    client: Client,
    api_key: Option<String>,
}

impl MusixmatchProvider {
    pub fn new(key: Option<String>) -> Self {
        Self {
            client: Client::builder()
                .timeout(Duration::from_secs(10))
                .build()
                .unwrap(),
            api_key: key,
        }
    }
}

#[async_trait]
impl LyricsProvider for MusixmatchProvider {
    async fn search(&self, track: &TrackInfo) -> Result<Option<LyricsData>, Box<dyn std::error::Error + Send + Sync>> {
        let Some(key) = &self.api_key else { return Ok(None); };

        let url = format!(
            "https://api.musixmatch.com/ws/1.1/matcher.lyrics.get?q_track={}&q_artist={}&apikey={}",
            urlencoding::encode(&track.title),
            urlencoding::encode(&track.artist),
            key
        );

        let response = self.client.get(&url).send().await?;
        if !response.status().is_success() {
            return Ok(None);
        }

        #[derive(Deserialize)]
        struct MMResponse {
            message: MMMessage,
        }

        #[derive(Deserialize)]
        struct MMMessage {
            body: MMBoy,
        }

        #[derive(Deserialize)]
        struct MMBoy {
            lyrics: MMLyrics,
        }

        #[derive(Deserialize)]
        struct MMLyrics {
            lyrics_body: String,
        }

        let data: MMResponse = response.json().await?;
        let lyrics_text = data.message.body.lyrics.lyrics_body;

        let lyrics_text = lyrics_text
            .split("*******")
            .next()
            .unwrap_or(&lyrics_text)
            .trim()
            .to_string();

        let lines = lyrics_text.lines()
            .filter(|l| !l.trim().is_empty())
            .enumerate()
            .map(|(i, l)| LyricsLine {
                time: (i as u64) * 3000,
                text: l.to_string(),
                translation: None,
            })
            .collect();

        Ok(Some(LyricsData {
            track_id: format!("musixmatch-{}-{}", track.artist, track.title).to_lowercase().replace(' ', "-"),
            title: track.title.clone(),
            artist: track.artist.clone(),
            synced: false,
            lines,
            source: "musixmatch".to_string(),
            fetched_at: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        }))
    }

    fn name(&self) -> &'static str {
        "Musixmatch"
    }
}

pub enum LyricsProviderKind {
    LrcLib(LrcLibProvider),
    Genius(GeniusProvider),
    Musixmatch(MusixmatchProvider),
}

impl LyricsProviderKind {
    pub async fn search(&self, track: &TrackInfo) -> Result<Option<LyricsData>, Box<dyn std::error::Error + Send + Sync>> {
        match self {
            LyricsProviderKind::LrcLib(p) => p.search(track).await,
            LyricsProviderKind::Genius(p) => p.search(track).await,
            LyricsProviderKind::Musixmatch(p) => p.search(track).await,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            LyricsProviderKind::LrcLib(p) => p.name(),
            LyricsProviderKind::Genius(p) => p.name(),
            LyricsProviderKind::Musixmatch(p) => p.name(),
        }
    }
}

pub struct MultiProvider {
    providers: Vec<LyricsProviderKind>,
}

impl MultiProvider {
    pub fn new() -> Self {
        let providers = vec![
            LyricsProviderKind::LrcLib(LrcLibProvider::new()),
            LyricsProviderKind::Genius(GeniusProvider::new(std::env::var("GENIUS_API_TOKEN").ok())),
            LyricsProviderKind::Musixmatch(MusixmatchProvider::new(std::env::var("MUSIXMATCH_API_KEY").ok())),
        ];

        Self { providers }
    }

    pub async fn search(&self, track: &TrackInfo) -> Result<Option<LyricsData>, Box<dyn std::error::Error + Send + Sync>> {
        for provider in &self.providers {
            match provider.search(track).await {
                Ok(Some(lyrics)) => {
                    log::debug!("Found lyrics via {}", provider.name());
                    return Ok(Some(lyrics));
                }
                Ok(None) => {
                    log::debug!("No lyrics found via {}", provider.name());
                }
                Err(e) => {
                    log::warn!("Error from {}: {}", provider.name(), e);
                }
            }
        }
        Ok(None)
    }
}

fn parse_lrc(lrc_text: &str) -> Vec<LyricsLine> {
    let mut lines = Vec::new();
    let time_regex = regex::Regex::new(r"\[(\d{2}):(\d{2})(?:\.(\d{2,3}))?\]").unwrap();

    for line in lrc_text.lines() {
        let matches: Vec<_> = time_regex.find_iter(line).collect();
        let text = time_regex.replace_all(line, "").trim().to_string();

        if text.is_empty() {
            continue;
        }

        for m in matches {
            let cap = time_regex.captures(m.as_str()).unwrap();
            let minutes: u64 = cap[1].parse().unwrap_or(0);
            let seconds: u64 = cap[2].parse().unwrap_or(0);
            let ms: u64 = cap.get(3).map(|m| m.as_str().parse().unwrap_or(0)).unwrap_or(0);
            let ms = match ms {
                m if m < 100 => m * 10,
                m if m < 1000 => m,
                _ => 0,
            };
            let time = (minutes * 60 + seconds) * 1000 + ms;
            lines.push(LyricsLine {
                time,
                text: text.clone(),
                translation: None,
            });
        }
    }

    lines.sort_by_key(|l| l.time);
    lines
}

fn extract_genius_lyrics(html: &str) -> Option<String> {
    let start_marker = "data-lyrics-container=\"true\"";
    let mut result = String::new();

    for part in html.split(start_marker).skip(1) {
        if let Some(end) = part.find("</div>") {
            let content = &part[..end];
            let text = strip_html_tags(content);
            if !text.trim().is_empty() {
                result.push_str(&text);
                result.push('\n');
            }
        }
    }

    if result.trim().is_empty() {
        None
    } else {
        Some(result)
    }
}

fn strip_html_tags(html: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => result.push(c),
            _ => {}
        }
    }
    result
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&nbsp;", " ")
}
