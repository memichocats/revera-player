//! Database layer using SQLx with SQLite

use std::path::Path;
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool, Row, FromRow};
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;
use crate::Result;

/// Database connection pool
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    /// Create new database connection and run migrations
    pub async fn new(db_path: &Path) -> Result<Self> {
        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(
                sqlx::sqlite::SqliteConnectOptions::new()
                    .filename(db_path)
                    .create_if_missing(true)
                    .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
                    .synchronous(sqlx::sqlite::SqliteSynchronous::Normal)
                    .busy_timeout(std::time::Duration::from_secs(30))
            )
            .await?;

        // Run migrations
        sqlx::migrate!("./migrations").run(&pool).await?;

        Ok(Self { pool })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}

/// Playlist model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub source: String, // "spotify", "ytmusic", "local", "mornye"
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

/// Track model
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Track {
    pub id: String,
    pub playlist_id: Option<String>,
    pub position: Option<i32>,
    pub title: String,
    pub artists: String, // JSON array of artist names
    pub album: Option<String>,
    pub album_id: Option<String>,
    pub duration_ms: i32,
    pub isrc: Option<String>,
    pub source: String, // "spotify", "ytmusic", "local", "mornye"
    pub source_id: String,
    pub source_uri: Option<String>, // spotify:track:..., ytmusic:videoId
    pub cover_url: Option<String>,
    pub local_path: Option<String>, // Path to downloaded file
    pub quality: Option<String>, // "HI-RES", "CD", "SMALL", "MP3_320", etc.
    pub bit_depth: Option<i32>,
    pub sample_rate: Option<i32>,
    pub file_size: Option<i64>,
    pub downloaded_at: Option<DateTime<Utc>>,
    pub play_count: i32,
    pub last_played_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Playback history
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PlaybackHistory {
    pub id: String,
    pub track_id: String,
    pub played_at: DateTime<Utc>,
    pub position_ms: i32,
    pub completed: bool,
    pub source: String, // "spotify", "local", "mornye", "ytmusic"
}

/// Download job tracking
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct DownloadJob {
    pub id: String,
    pub mornye_job_id: Option<String>,
    pub track_id: String,
    pub playlist_id: Option<String>,
    pub status: String, // "queued", "downloading", "completed", "failed"
    pub quality: String,
    pub provider: Option<String>,
    pub error: Option<String>,
    pub progress: f32,
    pub file_path: Option<String>,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub completed_at: Option<DateTime<Utc>>,
}

/// User settings (key-value store)
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Setting {
    pub key: String,
    pub value: String, // JSON string
    pub updated_at: DateTime<Utc>,
}

/// Extension info
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Extension {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub manifest: String, // JSON
    pub enabled: bool,
    pub installed_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Sync state for playlists
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct SyncState {
    pub id: String,
    pub playlist_id: String,
    pub source: String,
    pub last_synced_at: DateTime<Utc>,
    pub last_track_count: i32,
    pub status: String, // "synced", "pending", "error"
    pub error: Option<String>,
}

impl Database {
    // Playlist operations
    pub async fn insert_playlist(&self, playlist: &Playlist) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO playlists (id, name, description, source, source_id, cover_url, track_count, is_public, is_collaborative, owner_id, synced_at, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                description = excluded.description,
                cover_url = excluded.cover_url,
                track_count = excluded.track_count,
                is_public = excluded.is_public,
                is_collaborative = excluded.is_collaborative,
                owner_id = excluded.owner_id,
                synced_at = excluded.synced_at,
                updated_at = excluded.updated_at
            "#
        )
        .bind(&playlist.id)
        .bind(&playlist.name)
        .bind(&playlist.description)
        .bind(&playlist.source)
        .bind(&playlist.source_id)
        .bind(&playlist.cover_url)
        .bind(playlist.track_count)
        .bind(playlist.is_public)
        .bind(playlist.is_collaborative)
        .bind(&playlist.owner_id)
        .bind(playlist.synced_at)
        .bind(playlist.created_at)
        .bind(playlist.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_playlists(&self, source: Option<String>) -> Result<Vec<Playlist>> {
        let playlists = if let Some(src) = source {
            sqlx::query_as::<_, Playlist>("SELECT * FROM playlists WHERE source = ? ORDER BY name")
                .bind(src)
                .fetch_all(&self.pool)
                .await?
        } else {
            sqlx::query_as::<_, Playlist>("SELECT * FROM playlists ORDER BY source, name")
                .fetch_all(&self.pool)
                .await?
        };
        Ok(playlists)
    }

    pub async fn get_playlist(&self, id: &str) -> Result<Option<Playlist>> {
        let playlist = sqlx::query_as::<_, Playlist>("SELECT * FROM playlists WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?;
        Ok(playlist)
    }

    pub async fn delete_playlist(&self, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM playlists WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // Track operations
    pub async fn insert_track(&self, track: &Track) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO tracks (id, playlist_id, position, title, artists, album, album_id, duration_ms, isrc, source, source_id, source_uri, cover_url, local_path, quality, bit_depth, sample_rate, file_size, downloaded_at, play_count, last_played_at, created_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                playlist_id = excluded.playlist_id,
                position = excluded.position,
                title = excluded.title,
                artists = excluded.artists,
                album = excluded.album,
                album_id = excluded.album_id,
                duration_ms = excluded.duration_ms,
                isrc = excluded.isrc,
                source = excluded.source,
                source_id = excluded.source_id,
                source_uri = excluded.source_uri,
                cover_url = excluded.cover_url,
                local_path = excluded.local_path,
                quality = excluded.quality,
                bit_depth = excluded.bit_depth,
                sample_rate = excluded.sample_rate,
                file_size = excluded.file_size,
                downloaded_at = excluded.downloaded_at,
                play_count = excluded.play_count,
                last_played_at = excluded.last_played_at,
                updated_at = excluded.updated_at
            "#
        )
        .bind(&track.id)
        .bind(&track.playlist_id)
        .bind(track.position)
        .bind(&track.title)
        .bind(&track.artists)
        .bind(&track.album)
        .bind(&track.album_id)
        .bind(track.duration_ms)
        .bind(&track.isrc)
        .bind(&track.source)
        .bind(&track.source_id)
        .bind(&track.source_uri)
        .bind(&track.cover_url)
        .bind(&track.local_path)
        .bind(&track.quality)
        .bind(track.bit_depth)
        .bind(track.sample_rate)
        .bind(track.file_size)
        .bind(track.downloaded_at)
        .bind(track.play_count)
        .bind(track.last_played_at)
        .bind(track.created_at)
        .bind(track.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_tracks_for_playlist(&self, playlist_id: &str) -> Result<Vec<Track>> {
        let tracks = sqlx::query_as::<_, Track>(
            "SELECT * FROM tracks WHERE playlist_id = ? ORDER BY position"
        )
        .bind(playlist_id)
        .fetch_all(&self.pool)
        .await?;
        Ok(tracks)
    }

    pub async fn get_downloaded_tracks(&self) -> Result<Vec<Track>> {
        let tracks = sqlx::query_as::<_, Track>(
            "SELECT * FROM tracks WHERE local_path IS NOT NULL ORDER BY downloaded_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;
        Ok(tracks)
    }

    pub async fn get_recently_played(&self, limit: u32) -> Result<Vec<Track>> {
        let tracks = sqlx::query_as::<_, Track>(
            r#"
            SELECT t.* FROM tracks t
            INNER JOIN playback_history h ON t.id = h.track_id
            ORDER BY h.played_at DESC
            LIMIT ?
            "#
        )
        .bind(limit as i32)
        .fetch_all(&self.pool)
        .await?;
        Ok(tracks)
    }

    pub async fn increment_play_count(&self, track_id: &str) -> Result<()> {
        sqlx::query(
            "UPDATE tracks SET play_count = play_count + 1, last_played_at = ? WHERE id = ?"
        )
        .bind(Utc::now())
        .bind(track_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn update_track_local_path(&self, track_id: &str, path: &str, quality: &str, file_size: i64, bit_depth: Option<i32>, sample_rate: Option<i32>) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE tracks SET 
                local_path = ?, 
                quality = ?, 
                file_size = ?, 
                bit_depth = ?, 
                sample_rate = ?, 
                downloaded_at = ?,
                updated_at = ?
            WHERE id = ?
            "#
        )
        .bind(path)
        .bind(quality)
        .bind(file_size)
        .bind(bit_depth)
        .bind(sample_rate)
        .bind(Utc::now())
        .bind(Utc::now())
        .bind(track_id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // Playback history
    pub async fn add_playback_history(&self, history: &PlaybackHistory) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO playback_history (id, track_id, played_at, position_ms, completed, source)
            VALUES (?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&history.id)
        .bind(&history.track_id)
        .bind(history.played_at)
        .bind(history.position_ms)
        .bind(history.completed)
        .bind(&history.source)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // Download jobs
    pub async fn insert_download_job(&self, job: &DownloadJob) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO download_jobs (id, mornye_job_id, track_id, playlist_id, status, quality, provider, error, progress, file_path, created_at, started_at, completed_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            "#
        )
        .bind(&job.id)
        .bind(&job.mornye_job_id)
        .bind(&job.track_id)
        .bind(&job.playlist_id)
        .bind(&job.status)
        .bind(&job.quality)
        .bind(&job.provider)
        .bind(&job.error)
        .bind(job.progress)
        .bind(&job.file_path)
        .bind(job.created_at)
        .bind(job.started_at)
        .bind(job.completed_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn update_download_job(&self, job: &DownloadJob) -> Result<()> {
        sqlx::query(
            r#"
            UPDATE download_jobs SET
                mornye_job_id = ?,
                status = ?,
                provider = ?,
                error = ?,
                progress = ?,
                file_path = ?,
                started_at = ?,
                completed_at = ?
            WHERE id = ?
            "#
        )
        .bind(&job.mornye_job_id)
        .bind(&job.status)
        .bind(&job.provider)
        .bind(&job.error)
        .bind(job.progress)
        .bind(&job.file_path)
        .bind(job.started_at)
        .bind(job.completed_at)
        .bind(&job.id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_download_jobs(&self, status: Option<String>) -> Result<Vec<DownloadJob>> {
        let jobs = if let Some(st) = status {
            sqlx::query_as::<_, DownloadJob>("SELECT * FROM download_jobs WHERE status = ? ORDER BY created_at DESC")
                .bind(st)
                .fetch_all(&self.pool)
                .await?
        } else {
            sqlx::query_as::<_, DownloadJob>("SELECT * FROM download_jobs ORDER BY created_at DESC")
                .fetch_all(&self.pool)
                .await?
        };
        Ok(jobs)
    }

    // Settings
    pub async fn get_setting(&self, key: &str) -> Result<Option<String>> {
        let row = sqlx::query("SELECT value FROM settings WHERE key = ?")
            .bind(key)
            .fetch_optional(&self.pool)
            .await?;
        Ok(row.map(|r| r.get("value")))
    }

    pub async fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        sqlx::query(
            "INSERT INTO settings (key, value, updated_at) VALUES (?, ?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at"
        )
        .bind(key)
        .bind(value)
        .bind(Utc::now())
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    // Extensions
    pub async fn insert_extension(&self, ext: &Extension) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO extensions (id, name, version, description, author, manifest, enabled, installed_at, updated_at)
            VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(id) DO UPDATE SET
                name = excluded.name,
                version = excluded.version,
                description = excluded.description,
                author = excluded.author,
                manifest = excluded.manifest,
                enabled = excluded.enabled,
                updated_at = excluded.updated_at
            "#
        )
        .bind(&ext.id)
        .bind(&ext.name)
        .bind(&ext.version)
        .bind(&ext.description)
        .bind(&ext.author)
        .bind(&ext.manifest)
        .bind(ext.enabled)
        .bind(ext.installed_at)
        .bind(ext.updated_at)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn get_extensions(&self) -> Result<Vec<Extension>> {
        let exts = sqlx::query_as::<_, Extension>("SELECT * FROM extensions ORDER BY name")
            .fetch_all(&self.pool)
            .await?;
        Ok(exts)
    }

    pub async fn delete_extension(&self, id: &str) -> Result<()> {
        sqlx::query("DELETE FROM extensions WHERE id = ?")
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    // Sync state
    pub async fn upsert_sync_state(&self, state: &SyncState) -> Result<()> {
        sqlx::query(
            r#"
            INSERT INTO sync_state (id, playlist_id, source, last_synced_at, last_track_count, status, error)
            VALUES (?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(playlist_id, source) DO UPDATE SET
                last_synced_at = excluded.last_synced_at,
                last_track_count = excluded.last_track_count,
                status = excluded.status,
                error = excluded.error
            "#
        )
        .bind(&state.id)
        .bind(&state.playlist_id)
        .bind(&state.source)
        .bind(state.last_synced_at)
        .bind(state.last_track_count)
        .bind(&state.status)
        .bind(&state.error)
        .execute(&self.pool)
        .await?;
        Ok(())
    }
}