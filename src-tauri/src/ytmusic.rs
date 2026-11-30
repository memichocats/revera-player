//! YouTube Music client using InnerTube API

use std::sync::Arc;
use parking_lot::Mutex;
use reqwest::{Client, header::{HeaderMap, HeaderValue, COOKIE, AUTHORIZATION, USER_AGENT, ORIGIN, REFERER, CONTENT_TYPE}};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use chrono::{DateTime, Utc};
use crate::Result;
use std::collections::HashMap;

/// YTMusic client configuration
#[derive(Debug, Clone)]
pub struct YTMusicConfig {
    pub client_version: String,
    pub language: String,
    pub country: String,
    pub user_agent: String,
}

impl Default for YTMusicConfig {
    fn default() -> Self {
        Self {
            client_version: "1.20251103.01.00".to_string(),
            language: "en".to_string(),
            country: "US".to_string(),
            user_agent: "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/141.0.0.0 Safari/537.36".to_string(),
        }
    }
}

/// YTMusic client - gets cookies dynamically from shared storage
pub struct YTMusicClient {
    client: Client,
    config: YTMusicConfig,
    base_url: String,
    cookie_storage: Arc<Mutex<Option<String>>>,
}

impl YTMusicClient {
    pub fn new(cookie_storage: Arc<Mutex<Option<String>>>) -> Result<Self> {
        let config = YTMusicConfig::default();
        
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .build()?;

        Ok(Self {
            client,
            config,
            base_url: "https://music.youtube.com/youtubei/v1".to_string(),
            cookie_storage,
        })
    }

    fn get_current_cookies(&self) -> Option<String> {
        self.cookie_storage.lock().clone()
    }

    fn build_headers(&self, cookie: &str) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(USER_AGENT, HeaderValue::from_str(&self.config.user_agent)?);
        headers.insert(ORIGIN, HeaderValue::from_str("https://music.youtube.com")?);
        // InnerTube's WEB_REMIX client sends X-Origin alongside Origin.
        headers.insert("X-Origin", HeaderValue::from_static("https://music.youtube.com"));
        headers.insert(REFERER, HeaderValue::from_str("https://music.youtube.com/")?);
        headers.insert(CONTENT_TYPE, HeaderValue::from_str("application/json")?);
        headers.insert("X-Goog-AuthUser", HeaderValue::from_static("0"));
        headers.insert("X-YouTube-Client-Name", HeaderValue::from_static("67"));
        headers.insert("X-YouTube-Client-Version", HeaderValue::from_str(&self.config.client_version)?);
        headers.insert(COOKIE, HeaderValue::from_str(cookie)?);
        
        // SAPISIDHASH auth header
        let sapisid = self.extract_sapisid(cookie);
        if let Some(sid) = sapisid {
            let now = chrono::Utc::now().timestamp();
            let hash = self.compute_sapisid_hash(&sid, now);
            headers.insert(AUTHORIZATION, HeaderValue::from_str(&format!("SAPISIDHASH {} {}", now, hash))?);
        }
        
        Ok(headers)
    }

    fn extract_sapisid(&self, cookie: &str) -> Option<String> {
        // Split on the FIRST '=' only: cookie values can contain '=' themselves.
        for part in cookie.split(';') {
            let part = part.trim();
            if let Some(eq) = part.find('=') {
                let name = &part[..eq];
                let value = &part[eq + 1..];
                if name.eq_ignore_ascii_case("SAPISID")
                    || name.eq_ignore_ascii_case("__Secure-3PAPISID")
                {
                    if !value.is_empty() {
                        return Some(value.to_string());
                    }
                }
            }
        }
        None
    }

    fn compute_sapisid_hash(&self, sapisid: &str, now: i64) -> String {
        use sha1::{Sha1, Digest};
        let mut hasher = Sha1::new();
        hasher.update(format!("{} {} https://music.youtube.com", now, sapisid).as_bytes());
        let result = hasher.finalize();
        result.iter().map(|b| format!("{:02x}", b)).collect::<String>()
    }

    fn build_context(&self) -> Value {
        json!({
            "context": {
                "client": {
                    "clientName": "WEB_REMIX",
                    "clientVersion": self.config.client_version,
                    "hl": self.config.language,
                    "gl": self.config.country,
                }
            }
        })
    }

    async fn post(&self, endpoint: &str, mut body: Value, query: Option<HashMap<String, String>>) -> Result<Value> {
        let cookie = self.get_current_cookies()
            .ok_or_else(|| crate::Error::AuthFailed("Not signed in to YouTube Music".to_string()))?;
        
        let headers = self.build_headers(&cookie)?;
        
        let mut url = format!("{}/{}", self.base_url, endpoint);
        let mut params: Vec<(String, String)> = vec![("prettyPrint".to_string(), "false".to_string())];
        if let Some(q) = query {
            params.extend(q);
        }
        let query_string: Vec<String> = params
            .iter()
            .map(|(k, v)| format!("{}={}", urlencoding::encode(k), urlencoding::encode(v)))
            .collect();
        url.push('?');
        url.push_str(&query_string.join("&"));
        
        // Merge context into body
        if let Value::Object(ref mut map) = body {
            if let Value::Object(context) = self.build_context() {
                for (k, v) in context {
                    map.insert(k, v);
                }
            }
        }
        
        let response = self.client
            .post(&url)
            .headers(headers)
            .json(&body)
            .send()
            .await?;
        
        if response.status() == 401 || response.status() == 403 {
            return Err(crate::Error::AuthFailed("YouTube Music session expired".to_string()));
        }
        
        if !response.status().is_success() {
            return Err(crate::Error::Http(response.error_for_status().unwrap_err()));
        }
        
        let json: Value = response.json().await?;
        Ok(json)
    }

    // ==================== Search ====================
    
    pub async fn search(
        &self,
        query: String,
        filter: Option<String>,
        limit: Option<u32>,
    ) -> Result<YTMusicSearchResult> {
        let mut body = json!({ "query": query });
        
        if let Some(f) = filter {
            body["params"] = json!(f);
        }
        
        let response = self.post("search", body, None).await?;
        Ok(YTMusicSearchResult::from_response(response)?)
    }

    // ==================== Browse ====================
    
    pub async fn get_home(&self) -> Result<Value> {
        let body = json!({ "browseId": "FEmusic_home" });
        self.post("browse", body, None).await
    }

    pub async fn get_track(&self, video_id: String) -> Result<YTMusicTrack> {
        let body = json!({ "videoId": video_id });
        let response = self.post("next", body, None).await?;
        Ok(YTMusicTrack::from_watch_next(response)?)
    }

    pub async fn get_album(&self, browse_id: String) -> Result<YTMusicAlbum> {
        let body = json!({ "browseId": browse_id });
        let response = self.post("browse", body, None).await?;
        Ok(YTMusicAlbum::from_browse(response)?)
    }

    pub async fn get_artist(&self, browse_id: String) -> Result<YTMusicArtist> {
        let body = json!({ "browseId": browse_id });
        let response = self.post("browse", body, None).await?;
        Ok(YTMusicArtist::from_browse(response)?)
    }

    pub async fn get_playlist(&self, browse_id: String, limit: Option<u32>) -> Result<YTMusicPlaylist> {
        let mut body = json!({ "browseId": browse_id });
        if let Some(l) = limit {
            body["limit"] = json!(l);
        }
        let response = self.post("browse", body, None).await?;
        Ok(YTMusicPlaylist::from_browse(response)?)
    }

    pub async fn get_watch_next(&self, video_id: String) -> Result<Value> {
        let body = json!({
            "videoId": video_id,
            "isAudioOnly": true
        });
        self.post("next", body, None).await
    }

    pub async fn browse_more(&self, continuation: String) -> Result<Value> {
        let body = json!({ "continuation": continuation });
        let query: HashMap<String, String> = [
            ("ctoken".to_string(), continuation.clone()),
            ("continuation".to_string(), continuation.clone()),
            ("type".to_string(), "next".to_string()),
        ]
        .into_iter()
        .collect();
        self.post("browse", body, Some(query)).await
    }

    // ==================== Auth helpers ====================
    
    pub fn is_signed_in(&self) -> bool {
        self.get_current_cookies()
            .and_then(|c| self.extract_sapisid(&c))
            .is_some()
    }

    pub fn set_cookies(&mut self, cookies: String) {
        *self.cookie_storage.lock() = Some(cookies);
    }

    pub fn get_cookies(&self) -> Option<String> {
        self.get_current_cookies()
    }
}

/// Search result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicSearchResult {
    pub tracks: Vec<YTMusicTrack>,
    pub albums: Vec<YTMusicAlbum>,
    pub artists: Vec<YTMusicArtist>,
    pub playlists: Vec<YTMusicPlaylist>,
    pub videos: Vec<YTMusicVideo>,
}

impl YTMusicSearchResult {
    fn from_response(response: Value) -> Result<Self> {
        // Parse the complex YouTube Music search response
        // This is a simplified version - real implementation would be more complex
        let mut tracks = Vec::new();
        let mut albums = Vec::new();
        let mut artists = Vec::new();
        let mut playlists = Vec::new();
        let mut videos = Vec::new();

        // Navigate the response structure
        if let Some(contents) = response.get("contents") {
            if let Some(tabbed) = contents.get("tabbedSearchResultsRenderer") {
                if let Some(tabs) = tabbed.get("tabs").and_then(|t| t.as_array()) {
                    for tab in tabs {
                        if let Some(tab_content) = tab.get("tabRenderer").and_then(|t| t.get("content")) {
                            Self::parse_search_section(tab_content, &mut tracks, &mut albums, &mut artists, &mut playlists, &mut videos);
                        }
                    }
                }
            }
        }

        Ok(Self { tracks, albums, artists, playlists, videos })
    }

    fn parse_search_section(
        section: &Value,
        tracks: &mut Vec<YTMusicTrack>,
        albums: &mut Vec<YTMusicAlbum>,
        artists: &mut Vec<YTMusicArtist>,
        playlists: &mut Vec<YTMusicPlaylist>,
        videos: &mut Vec<YTMusicVideo>,
    ) {
        // Parse musicShelfRenderer, musicCarouselShelfRenderer, etc.
        // This is a simplified parser
        if let Some(items) = section.get("contents").and_then(|c| c.as_array()) {
            for item in items {
                if let Some(renderer) = item.get("musicShelfRenderer") {
                    if let Some(contents) = renderer.get("contents").and_then(|c| c.as_array()) {
                        for content in contents {
                            if let Some(track) = YTMusicTrack::from_music_item(content) {
                                tracks.push(track);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Track model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicTrack {
    pub video_id: String,
    pub title: String,
    pub artists: Vec<YTMusicArtistRef>,
    pub album: Option<YTMusicAlbumRef>,
    pub duration_ms: u64,
    pub duration_text: String,
    pub thumbnails: Vec<YTMusicThumbnail>,
    pub is_explicit: bool,
    pub play_count: Option<String>,
    pub video_type: String,
}

impl YTMusicTrack {
    fn from_watch_next(response: Value) -> Result<Self> {
        // Parse watch next response
        // Simplified - real implementation would parse the full structure
        let video_id = response.get("videoId")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        Ok(Self {
            video_id,
            title: "".to_string(),
            artists: vec![],
            album: None,
            duration_ms: 0,
            duration_text: "".to_string(),
            thumbnails: vec![],
            is_explicit: false,
            play_count: None,
            video_type: "MUSIC_VIDEO_TYPE_OMV".to_string(),
        })
    }

    fn from_music_item(item: &Value) -> Option<Self> {
        // Parse musicResponsiveListItemRenderer or musicTwoRowItemRenderer
        None // Simplified
    }
}

/// Album model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicAlbum {
    pub browse_id: String,
    pub title: String,
    pub artists: Vec<YTMusicArtistRef>,
    pub year: Option<String>,
    pub track_count: u32,
    pub duration_ms: u64,
    pub thumbnails: Vec<YTMusicThumbnail>,
    pub tracks: Vec<YTMusicTrack>,
    pub description: Option<String>,
}

impl YTMusicAlbum {
    fn from_browse(response: Value) -> Result<Self> {
        Ok(Self {
            browse_id: "".to_string(),
            title: "".to_string(),
            artists: vec![],
            year: None,
            track_count: 0,
            duration_ms: 0,
            thumbnails: vec![],
            tracks: vec![],
            description: None,
        })
    }
}

/// Artist model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicArtist {
    pub browse_id: String,
    pub name: String,
    pub subscribers: Option<String>,
    pub thumbnails: Vec<YTMusicThumbnail>,
    pub description: Option<String>,
    pub albums: Vec<YTMusicAlbumRef>,
    pub singles: Vec<YTMusicAlbumRef>,
    pub related_artists: Vec<YTMusicArtistRef>,
}

impl YTMusicArtist {
    fn from_browse(response: Value) -> Result<Self> {
        Ok(Self {
            browse_id: "".to_string(),
            name: "".to_string(),
            subscribers: None,
            thumbnails: vec![],
            description: None,
            albums: vec![],
            singles: vec![],
            related_artists: vec![],
        })
    }
}

/// Playlist model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicPlaylist {
    pub browse_id: String,
    pub title: String,
    pub author: String,
    pub author_id: Option<String>,
    pub track_count: u32,
    pub duration_ms: u64,
    pub thumbnails: Vec<YTMusicThumbnail>,
    pub tracks: Vec<YTMusicTrack>,
    pub description: Option<String>,
    pub privacy: String,
}

impl YTMusicPlaylist {
    fn from_browse(response: Value) -> Result<Self> {
        Ok(Self {
            browse_id: "".to_string(),
            title: "".to_string(),
            author: "".to_string(),
            author_id: None,
            track_count: 0,
            duration_ms: 0,
            thumbnails: vec![],
            tracks: vec![],
            description: None,
            privacy: "".to_string(),
        })
    }
}

/// Video model
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicVideo {
    pub video_id: String,
    pub title: String,
    pub author: String,
    pub author_id: String,
    pub duration_ms: u64,
    pub thumbnails: Vec<YTMusicThumbnail>,
    pub view_count: Option<String>,
    pub published_time: Option<String>,
}

/// Reference types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicArtistRef {
    pub name: String,
    pub browse_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicAlbumRef {
    pub title: String,
    pub browse_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YTMusicThumbnail {
    pub url: String,
    pub width: u32,
    pub height: u32,
}