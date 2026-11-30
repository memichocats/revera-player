//! Library management - playlists, tracks, sync

use std::sync::Arc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::Result;
use crate::database::{Database, Playlist as DbPlaylist, Track as DbTrack, PlaybackHistory, SyncState};
use crate::mornye::MornyeClient;
use crate::settings::{Settings, DownloadQuality};
use chrono::{DateTime, Utc};
use uuid::Uuid;

/// Playlist source
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PlaylistSource {
    Spotify,
    YtMusic,
    Local,
    Mornye,
}

impl std::str::FromStr for PlaylistSource {
    type Err = crate::Error;
    fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "spotify" => Ok(Self::Spotify),
            "ytmusic" | "youtube_music" => Ok(Self::YtMusic),
            "local" => Ok(Self::Local),
            "mornye" => Ok(Self::Mornye),
            _ => Err(crate::Error::InvalidState(format!("Unknown playlist source: {}", s))),
        }
    }
}

impl std::fmt::Display for PlaylistSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Spotify => "spotify",
            Self::YtMusic => "ytmusic",
            Self::Local => "local",
            Self::Mornye => "mornye",
        })
    }
}

/// Playlist for UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub source: String,
    pub source_id: String,
    pub cover_url: Option<String>,
    pub track_count: i32,
    pub is_public: bool,
    pub is_collaborative: bool,
    pub owner_id: Option<String>,
    pub synced_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<DbPlaylist> for Playlist {
    fn from(p: DbPlaylist) -> Self {
        Self {
            id: p.id,
            name: p.name,
            description: p.description,
            source: p.source,
            source_id: p.source_id,
            cover_url: p.cover_url,
            track_count: p.track_count,
            is_public: p.is_public,
            is_collaborative: p.is_collaborative,
            owner_id: p.owner_id,
            synced_at: p.synced_at,
            created_at: p.created_at,
            updated_at: p.updated_at,
        }
    }
}

/// Track for UI
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub playlist_id: Option<String>,
    pub position: Option<i32>,
    pub title: String,
    pub artists: String,
    pub album: Option<String>,
    pub album_id: Option<String>,
    pub duration_ms: i32,
    pub isrc: Option<String>,
    pub source: String,
    pub source_id: String,
    pub source_uri: Option<String>,
    pub cover_url: Option<String>,
    pub local_path: Option<String>,
    pub quality: Option<String>,
    pub bit_depth: Option<i32>,
    pub sample_rate: Option<i32>,
    pub file_size: Option<i64>,
    pub downloaded_at: Option<DateTime<Utc>>,
    pub play_count: i32,
    pub last_played_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<DbTrack> for Track {
    fn from(t: DbTrack) -> Self {
        Self {
            id: t.id,
            playlist_id: t.playlist_id,
            position: t.position,
            title: t.title,
            artists: t.artists,
            album: t.album,
            album_id: t.album_id,
            duration_ms: t.duration_ms,
            isrc: t.isrc,
            source: t.source,
            source_id: t.source_id,
            source_uri: t.source_uri,
            cover_url: t.cover_url,
            local_path: t.local_path,
            quality: t.quality,
            bit_depth: t.bit_depth,
            sample_rate: t.sample_rate,
            file_size: t.file_size,
            downloaded_at: t.downloaded_at,
            play_count: t.play_count,
            last_played_at: t.last_played_at,
            created_at: t.created_at,
            updated_at: t.updated_at,
        }
    }
}

/// Library manager
#[derive(Clone)]
pub struct LibraryManager {
    db: Arc<Database>,
    mornye: Arc<MornyeClient>,
    settings: Arc<Settings>,
}

impl LibraryManager {
    pub fn new(db: Arc<Database>, mornye: Arc<MornyeClient>, settings: Arc<Settings>) -> Self {
        Self { db, mornye, settings }
    }

    pub async fn get_playlists(&self, source: Option<PlaylistSource>) -> Result<Vec<Playlist>> {
        let playlists = self.db.get_playlists(source.map(|s| s.to_string())).await?;
        Ok(playlists.into_iter().map(Into::into).collect())
    }

    pub async fn get_playlist_tracks(&self, playlist_id: &str) -> Result<Vec<Track>> {
        let tracks = self.db.get_tracks_for_playlist(playlist_id).await?;
        Ok(tracks.into_iter().map(Into::into).collect())
    }

    pub async fn create_playlist(&self, name: String, description: Option<String>, is_public: bool) -> Result<Playlist> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now();
        
        let playlist = DbPlaylist {
            id: id.clone(),
            name,
            description,
            source: "local".to_string(),
            source_id: id.clone(),
            cover_url: None,
            track_count: 0,
            is_public,
            is_collaborative: false,
            owner_id: None,
            synced_at: None,
            created_at: now,
            updated_at: now,
        };
        
        self.db.insert_playlist(&playlist).await?;
        Ok(playlist.into())
    }

    pub async fn update_playlist(&self, playlist_id: &str, name: Option<String>, description: Option<String>, is_public: Option<bool>) -> Result<Playlist> {
        let mut playlist = self.db.get_playlist(playlist_id).await?
            .ok_or_else(|| crate::Error::NotFound("Playlist not found".to_string()))?;
        
        if let Some(n) = name { playlist.name = n; }
        if let Some(d) = description { playlist.description = Some(d); }
        if let Some(p) = is_public { playlist.is_public = p; }
        playlist.updated_at = Utc::now();
        
        self.db.insert_playlist(&playlist).await?;
        Ok(playlist.into())
    }

    pub async fn delete_playlist(&self, playlist_id: &str) -> Result<()> {
        self.db.delete_playlist(playlist_id).await
    }

    pub async fn add_tracks(&self, playlist_id: &str, track_uris: Vec<String>) -> Result<usize> {
        let mut added = 0;
        for uri in track_uris {
            // Parse URI and create track
            if let Some(track) = self.parse_track_uri(&uri).await? {
                self.db.insert_track(&track).await?;
                added += 1;
            }
        }
        Ok(added)
    }

    pub async fn remove_tracks(&self, playlist_id: &str, track_ids: Vec<String>) -> Result<usize> {
        // TODO: Implement track removal
        Ok(0)
    }

    async fn parse_track_uri(&self, uri: &str) -> Result<Option<DbTrack>> {
        // Parse spotify:track:..., ytmusic:..., file://..., etc.
        // Simplified for now
        Ok(None)
    }

    pub async fn import_spotify_playlists(&self) -> Result<usize> {
        // Use Spotify API to fetch user playlists
        // Then create local playlist entries
        // This would use the Spotify auth from AppState
        Ok(0)
    }

    pub async fn sync_downloads(&self) -> Result<usize> {
        // Poll Mornye for completed downloads and update local tracks
        let jobs = self.mornye.get_downloads().await?;
        let mut synced = 0;
        
        for job in jobs {
            if job.status == "completed" {
                if let Some(tracks) = job.tracks {
                    for track in tracks {
                        // Find local track by ISRC or metadata and update
                        // This is simplified
                        synced += 1;
                    }
                }
            }
        }
        
        Ok(synced)
    }

    pub async fn get_downloaded_tracks(&self) -> Result<Vec<Track>> {
        let tracks = self.db.get_downloaded_tracks().await?;
        Ok(tracks.into_iter().map(Into::into).collect())
    }

    pub async fn get_recently_played(&self, limit: u32) -> Result<Vec<Track>> {
        let tracks = self.db.get_recently_played(limit).await?;
        Ok(tracks.into_iter().map(Into::into).collect())
    }

    pub async fn add_playback_history(&self, track_id: &str, position_ms: i32, completed: bool, source: &str) -> Result<()> {
        let history = PlaybackHistory {
            id: Uuid::new_v4().to_string(),
            track_id: track_id.to_string(),
            played_at: Utc::now(),
            position_ms,
            completed,
            source: source.to_string(),
        };
        self.db.add_playback_history(&history).await?;
        self.db.increment_play_count(track_id).await?;
        Ok(())
    }

    pub async fn queue_download(&self, track: &Track, quality: DownloadQuality) -> Result<String> {
        let url = track.source_uri.as_ref()
            .ok_or_else(|| crate::Error::InvalidState("Track has no source URI".to_string()))?;
        
        let job_id = self.mornye.download(url.clone(), quality.as_str().to_string()).await?;
        
        // Track download job
        let download_job = crate::database::DownloadJob {
            id: Uuid::new_v4().to_string(),
            mornye_job_id: Some(job_id.clone()),
            track_id: track.id.clone(),
            playlist_id: track.playlist_id.clone(),
            status: "queued".to_string(),
            quality: quality.as_str().to_string(),
            provider: None,
            error: None,
            progress: 0.0,
            file_path: None,
            created_at: Utc::now(),
            started_at: None,
            completed_at: None,
        };
        self.db.insert_download_job(&download_job).await?;
        
        Ok(job_id)
    }
}