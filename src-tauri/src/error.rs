//! Error types for Revera Player

use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Error, Debug)]
pub enum Error {
    #[error("Database error: {0}")]
    Database(#[from] sqlx::Error),

    #[error("HTTP request failed: {0}")]
    Http(#[from] reqwest::Error),
    
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    
    #[error("TOML error: {0}")]
    Toml(#[from] toml::de::Error),
    
    #[error("Tauri error: {0}")]
    Tauri(#[from] tauri::Error),
    
    #[error("Audio error: {0}")]
    Audio(#[from] rodio::StreamError),

    #[error("Decoder error: {0}")]
    DecoderError(#[from] rodio::decoder::DecoderError),

    #[error("Play error: {0}")]
    PlayErr(#[from] rodio::PlayError),

    #[error("Audio decode error: {0}")]
    AudioDecode(#[from] symphonia::core::errors::Error),
    
    #[error("OAuth2 error: {0}")]
    OAuth2(String),

    #[error("URL parse error: {0}")]
    UrlParse(#[from] url::ParseError),

    #[error("Extension error: {0}")]
    Extension(#[from] rquickjs::Error),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),
    
    #[error("UTF-8 error: {0}")]
    Utf8(#[from] std::str::Utf8Error),
    
    #[error("Join error: {0}")]
    Join(#[from] tokio::task::JoinError),
    
    #[error("Time error: {0}")]
    Time(#[from] time::error::ComponentRange),
    
    #[error("UUID error: {0}")]
    Uuid(#[from] uuid::Error),
    
    #[error("Base64 error: {0}")]
    Base64(#[from] base64::DecodeError),

    #[error("Database migration error: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("Invalid HTTP header value: {0}")]
    InvalidHeaderValue(#[from] http::header::InvalidHeaderValue),

    #[error("Channel receive error: {0}")]
    Recv(#[from] tokio::sync::oneshot::error::RecvError),

    #[error("Missing configuration: {0}")]
    MissingConfig(String),
    
    #[error("Authentication failed: {0}")]
    AuthFailed(String),
    
    #[error("Not authenticated: {0}")]
    NotAuthenticated(String),
    
    #[error("Token expired: {0}")]
    TokenExpired(String),
    
    #[error("Rate limited: retry after {retry_after_secs} seconds")]
    RateLimited { retry_after_secs: u64 },
    
    #[error("Not found: {0}")]
    NotFound(String),
    
    #[error("Already exists: {0}")]
    AlreadyExists(String),
    
    #[error("Invalid state: {0}")]
    InvalidState(String),
    
    #[error("Operation cancelled")]
    Cancelled,
    
    #[error("Timeout: {0}")]
    Timeout(String),
    
    #[error("Sidecar not running: {0}")]
    SidecarNotRunning(String),
    
    #[error("Sidecar failed to start: {0}")]
    SidecarStartFailed(String),
    
    #[error("Extension not found: {0}")]
    ExtensionNotFound(String),
    
    #[error("Extension load failed: {0}")]
    ExtensionLoadFailed(String),
    
    #[error("Download failed: {0}")]
    DownloadFailed(String),
    
    #[error("Playback error: {0}")]
    PlaybackError(String),
    
    #[error("Library error: {0}")]
    LibraryError(String),
    
    #[error("Sync error: {0}")]
    SyncError(String),
    
    #[error("Encryption error: {0}")]
    EncryptionError(String),
    
    #[error("Decryption error: {0}")]
    DecryptionError(String),
    
    #[error("Migration error: {0}")]
    MigrationError(String),
    
    #[error("Unknown error: {0}")]
    Unknown(String),
}

impl From<Error> for String {
    fn from(err: Error) -> Self {
        err.to_string()
    }
}

impl serde::Serialize for Error {
    fn serialize<S>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}