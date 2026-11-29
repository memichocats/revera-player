-- Revera Player initial schema

-- Playlists table
CREATE TABLE IF NOT EXISTS playlists (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    source TEXT NOT NULL, -- 'spotify', 'ytmusic', 'local', 'mornye'
    source_id TEXT NOT NULL,
    cover_url TEXT,
    track_count INTEGER DEFAULT 0,
    is_public BOOLEAN DEFAULT 0,
    is_collaborative BOOLEAN DEFAULT 0,
    owner_id TEXT,
    synced_at DATETIME,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(source, source_id)
);

CREATE INDEX IF NOT EXISTS idx_playlists_source ON playlists(source);
CREATE INDEX IF NOT EXISTS idx_playlists_source_id ON playlists(source_id);

-- Tracks table
CREATE TABLE IF NOT EXISTS tracks (
    id TEXT PRIMARY KEY,
    playlist_id TEXT REFERENCES playlists(id) ON DELETE SET NULL,
    position INTEGER,
    title TEXT NOT NULL,
    artists TEXT NOT NULL, -- JSON array
    album TEXT,
    album_id TEXT,
    duration_ms INTEGER NOT NULL,
    isrc TEXT,
    source TEXT NOT NULL, -- 'spotify', 'ytmusic', 'local', 'mornye'
    source_id TEXT NOT NULL,
    source_uri TEXT, -- spotify:track:..., ytmusic:videoId
    cover_url TEXT,
    local_path TEXT, -- Path to downloaded file
    quality TEXT, -- 'HI-RES', 'CD', 'SMALL', 'MP3_320', etc.
    bit_depth INTEGER,
    sample_rate INTEGER,
    file_size INTEGER,
    downloaded_at DATETIME,
    play_count INTEGER DEFAULT 0,
    last_played_at DATETIME,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(source, source_id)
);

CREATE INDEX IF NOT EXISTS idx_tracks_playlist ON tracks(playlist_id);
CREATE INDEX IF NOT EXISTS idx_tracks_source ON tracks(source);
CREATE INDEX IF NOT EXISTS idx_tracks_source_id ON tracks(source_id);
CREATE INDEX IF NOT EXISTS idx_tracks_isrc ON tracks(isrc);
CREATE INDEX IF NOT EXISTS idx_tracks_local_path ON tracks(local_path);
CREATE INDEX IF NOT EXISTS idx_tracks_downloaded_at ON tracks(downloaded_at);

-- Playback history
CREATE TABLE IF NOT EXISTS playback_history (
    id TEXT PRIMARY KEY,
    track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    played_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    position_ms INTEGER DEFAULT 0,
    completed BOOLEAN DEFAULT 0,
    source TEXT NOT NULL, -- 'spotify', 'local', 'mornye', 'ytmusic'
);

CREATE INDEX IF NOT EXISTS idx_playback_history_track ON playback_history(track_id);
CREATE INDEX IF NOT EXISTS idx_playback_history_played_at ON playback_history(played_at);

-- Download jobs
CREATE TABLE IF NOT EXISTS download_jobs (
    id TEXT PRIMARY KEY,
    mornye_job_id TEXT,
    track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    playlist_id TEXT REFERENCES playlists(id) ON DELETE SET NULL,
    status TEXT NOT NULL, -- 'queued', 'downloading', 'completed', 'failed'
    quality TEXT NOT NULL,
    provider TEXT,
    error TEXT,
    progress REAL DEFAULT 0.0,
    file_path TEXT,
    created_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    started_at DATETIME,
    completed_at DATETIME
);

CREATE INDEX IF NOT EXISTS idx_download_jobs_track ON download_jobs(track_id);
CREATE INDEX IF NOT EXISTS idx_download_jobs_status ON download_jobs(status);
CREATE INDEX IF NOT EXISTS idx_download_jobs_mornye_job ON download_jobs(mornye_job_id);

-- Settings (key-value store)
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL, -- JSON string
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Extensions
CREATE TABLE IF NOT EXISTS extensions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    version TEXT NOT NULL,
    description TEXT,
    author TEXT,
    manifest TEXT NOT NULL, -- JSON
    enabled BOOLEAN DEFAULT 1,
    installed_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS idx_extensions_enabled ON extensions(enabled);

-- Sync state for playlists
CREATE TABLE IF NOT EXISTS sync_state (
    id TEXT PRIMARY KEY,
    playlist_id TEXT NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
    source TEXT NOT NULL,
    last_synced_at DATETIME NOT NULL DEFAULT CURRENT_TIMESTAMP,
    last_track_count INTEGER DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'pending', -- 'synced', 'pending', 'error'
    error TEXT,
    UNIQUE(playlist_id, source)
);

CREATE INDEX IF NOT EXISTS idx_sync_state_playlist ON sync_state(playlist_id);
CREATE INDEX IF NOT EXISTS idx_sync_state_status ON sync_state(status);

-- Trigger to update updated_at timestamps
CREATE TRIGGER IF NOT EXISTS update_playlists_timestamp
AFTER UPDATE ON playlists
BEGIN
    UPDATE playlists SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS update_tracks_timestamp
AFTER UPDATE ON tracks
BEGIN
    UPDATE tracks SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS update_extensions_timestamp
AFTER UPDATE ON extensions
BEGIN
    UPDATE extensions SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
END;

CREATE TRIGGER IF NOT EXISTS update_settings_timestamp
AFTER UPDATE ON settings
BEGIN
    UPDATE settings SET updated_at = CURRENT_TIMESTAMP WHERE key = NEW.key;
END;