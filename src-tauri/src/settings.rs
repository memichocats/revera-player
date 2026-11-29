//! Application settings management

use std::sync::Arc;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::RwLock;
use crate::Result;
use crate::database::Database;

/// Application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    // Spotify
    pub spotify_client_id: String,
    pub spotify_client_secret: String,
    
    // Mornye
    pub mornye_api_url: String,
    pub mornye_auto_start: bool,
    pub auto_start_mornye: bool,
    
    // Downloads
    pub download_quality: DownloadQuality,
    pub download_directory: String,
    pub download_embed_artwork: bool,
    pub download_create_playlist_folders: bool,
    pub download_organize_by_artist: bool,
    
    // Playback
    pub crossfade_duration: f32,
    pub gapless_playback: bool,
    pub normalization: bool,
    pub equalizer_enabled: bool,
    pub equalizer_preset: String,
    pub skip_silence: bool,
    pub playback_speed: f32,
    
    // UI
    pub theme: Theme,
    pub language: String,
    pub compact_mode: bool,
    pub show_lyrics: bool,
    pub show_visualizer: bool,
    
    // Library
    pub auto_import_spotify: bool,
    pub sync_on_startup: bool,
    pub monitor_downloads: bool,
    
    // Advanced
    pub log_level: String,
    pub enable_telemetry: bool,
    pub check_updates: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            spotify_client_id: String::new(),
            spotify_client_secret: String::new(),
            mornye_api_url: "http://127.0.0.1:8000/api/v1".to_string(),
            mornye_auto_start: true,
            auto_start_mornye: true,
            download_quality: DownloadQuality::Cd,
            download_directory: String::new(),
            download_embed_artwork: true,
            download_create_playlist_folders: true,
            download_organize_by_artist: true,
            crossfade_duration: 5.0,
            gapless_playback: true,
            normalization: true,
            equalizer_enabled: false,
            equalizer_preset: "Flat".to_string(),
            skip_silence: false,
            playback_speed: 1.0,
            theme: Theme::Dark,
            language: "en".to_string(),
            compact_mode: false,
            show_lyrics: true,
            show_visualizer: false,
            auto_import_spotify: true,
            sync_on_startup: true,
            monitor_downloads: true,
            log_level: "info".to_string(),
            enable_telemetry: false,
            check_updates: true,
        }
    }
}

/// Download quality options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DownloadQuality {
    HiRes,  // Best available (24-bit/96kHz+)
    Cd,     // CD quality (16-bit/44.1kHz FLAC)
    Small,  // Compressed (AAC/MP3)
    Mp3_320,
    Mp3_256,
    Mp3_128,
}

impl Default for DownloadQuality {
    fn default() -> Self {
        Self::Cd
    }
}

impl DownloadQuality {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::HiRes => "HI-RES",
            Self::Cd => "CD",
            Self::Small => "SMALL",
            Self::Mp3_320 => "MP3_320",
            Self::Mp3_256 => "MP3_256",
            Self::Mp3_128 => "MP3_128",
        }
    }

    pub fn all() -> Vec<Self> {
        vec![Self::HiRes, Self::Cd, Self::Small, Self::Mp3_320, Self::Mp3_256, Self::Mp3_128]
    }
}

/// Theme options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    System,
}

impl Default for Theme {
    fn default() -> Self {
        Self::Dark
    }
}

/// Settings manager
pub struct Settings {
    db: Arc<Database>,
    settings: Arc<RwLock<AppSettings>>,
    defaults: AppSettings,
}

impl Settings {
    pub async fn load(db: Arc<Database>, app_data_dir: &std::path::Path) -> Result<Self> {
        let mut settings = AppSettings::default();
        
        // Load from database
        let keys = [
            "spotify_client_id", "spotify_client_secret",
            "mornye_api_url", "mornye_auto_start", "auto_start_mornye",
            "download_quality", "download_directory", "download_embed_artwork",
            "download_create_playlist_folders", "download_organize_by_artist",
            "crossfade_duration", "gapless_playback", "normalization",
            "equalizer_enabled", "equalizer_preset", "skip_silence", "playback_speed",
            "theme", "language", "compact_mode", "show_lyrics", "show_visualizer",
            "auto_import_spotify", "sync_on_startup", "monitor_downloads",
            "log_level", "enable_telemetry", "check_updates",
        ];
        
        for key in keys {
            if let Some(value) = db.get_setting(key).await? {
                if let Ok(v) = serde_json::from_str::<Value>(&value) {
                    // Use reflection-like approach to set field
                    Self::set_field(&mut settings, key, v);
                }
            }
        }
        
        // Set download directory default
        if settings.download_directory.is_empty() {
            settings.download_directory = app_data_dir.join("Music").to_string_lossy().to_string();
        }
        
        Ok(Self {
            db,
            settings: Arc::new(RwLock::new(settings.clone())),
            defaults: settings,
        })
    }

    fn set_field(settings: &mut AppSettings, key: &str, value: Value) {
        match key {
            "spotify_client_id" => settings.spotify_client_id = value.as_str().unwrap_or_default().to_string(),
            "spotify_client_secret" => settings.spotify_client_secret = value.as_str().unwrap_or_default().to_string(),
            "mornye_api_url" => settings.mornye_api_url = value.as_str().unwrap_or_default().to_string(),
            "mornye_auto_start" => settings.mornye_auto_start = value.as_bool().unwrap_or(true),
            "auto_start_mornye" => settings.auto_start_mornye = value.as_bool().unwrap_or(true),
            "download_quality" => settings.download_quality = serde_json::from_value(value).unwrap_or_default(),
            "download_directory" => settings.download_directory = value.as_str().unwrap_or_default().to_string(),
            "download_embed_artwork" => settings.download_embed_artwork = value.as_bool().unwrap_or(true),
            "download_create_playlist_folders" => settings.download_create_playlist_folders = value.as_bool().unwrap_or(true),
            "download_organize_by_artist" => settings.download_organize_by_artist = value.as_bool().unwrap_or(true),
            "crossfade_duration" => settings.crossfade_duration = value.as_f64().unwrap_or(5.0) as f32,
            "gapless_playback" => settings.gapless_playback = value.as_bool().unwrap_or(true),
            "normalization" => settings.normalization = value.as_bool().unwrap_or(true),
            "equalizer_enabled" => settings.equalizer_enabled = value.as_bool().unwrap_or(false),
            "equalizer_preset" => settings.equalizer_preset = value.as_str().unwrap_or("Flat").to_string(),
            "skip_silence" => settings.skip_silence = value.as_bool().unwrap_or(false),
            "playback_speed" => settings.playback_speed = value.as_f64().unwrap_or(1.0) as f32,
            "theme" => settings.theme = serde_json::from_value(value).unwrap_or_default(),
            "language" => settings.language = value.as_str().unwrap_or("en").to_string(),
            "compact_mode" => settings.compact_mode = value.as_bool().unwrap_or(false),
            "show_lyrics" => settings.show_lyrics = value.as_bool().unwrap_or(true),
            "show_visualizer" => settings.show_visualizer = value.as_bool().unwrap_or(false),
            "auto_import_spotify" => settings.auto_import_spotify = value.as_bool().unwrap_or(true),
            "sync_on_startup" => settings.sync_on_startup = value.as_bool().unwrap_or(true),
            "monitor_downloads" => settings.monitor_downloads = value.as_bool().unwrap_or(true),
            "log_level" => settings.log_level = value.as_str().unwrap_or("info").to_string(),
            "enable_telemetry" => settings.enable_telemetry = value.as_bool().unwrap_or(false),
            "check_updates" => settings.check_updates = value.as_bool().unwrap_or(true),
            _ => {}
        }
    }

    pub async fn get_all(&self) -> AppSettings {
        self.settings.read().await.clone()
    }

    /// Snapshot of the settings without cloning everything (spotify credentials).
    pub async fn spotify_credentials(&self) -> (String, String) {
        let s = self.settings.read().await;
        (s.spotify_client_id.clone(), s.spotify_client_secret.clone())
    }

    pub async fn auto_start_mornye(&self) -> bool {
        self.settings.read().await.auto_start_mornye
    }

    pub fn db(&self) -> &Arc<Database> {
        &self.db
    }

    pub async fn set(&self, key: &str, value: Value) -> Result<()> {
        // Update in memory
        {
            let mut settings = self.settings.write().await;
            Self::set_field(&mut settings, key, value.clone());
        }
        
        // Persist to database
        self.db.set_setting(key, &value.to_string()).await?;
        
        Ok(())
    }

    pub async fn get_download_quality(&self) -> DownloadQuality {
        self.settings.read().await.download_quality
    }

    pub async fn set_download_quality(&self, quality: DownloadQuality) -> Result<()> {
        self.set("download_quality", serde_json::to_value(quality)?).await
    }

    pub async fn reset_to_defaults(&self) -> Result<()> {
        let defaults = self.defaults.clone();
        let mut settings = self.settings.write().await;
        *settings = defaults.clone();
        
        // Persist all defaults
        let value = serde_json::to_value(&defaults)?;
        if let Value::Object(map) = value {
            for (key, val) in map {
                self.db.set_setting(&key, &val.to_string()).await?;
            }
        }
        
        Ok(())
    }

    pub async fn export(&self) -> Result<Value> {
        let settings = self.settings.read().await;
        Ok(serde_json::to_value(&*settings)?)
    }

    pub async fn import(&self, value: Value) -> Result<()> {
        let settings: AppSettings = serde_json::from_value(value)?;
        let mut current = self.settings.write().await;
        *current = settings.clone();
        
        // Persist all
        let value = serde_json::to_value(&settings)?;
        if let Value::Object(map) = value {
            for (key, val) in map {
                self.db.set_setting(&key, &val.to_string()).await?;
            }
        }
        
        Ok(())
    }
}