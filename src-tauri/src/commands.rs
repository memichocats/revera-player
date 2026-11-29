//! Tauri command handlers

use std::sync::Arc;
use tauri::{State, AppHandle, Window};
use tauri_plugin_global_shortcut::GlobalShortcutExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    AppState, Result,
    spotify_auth::SpotifyAuthState,
    ytmusic_auth::YTMusicAuthState,
    ytmusic::{YTMusicSearchResult, YTMusicTrack, YTMusicAlbum, YTMusicArtist, YTMusicPlaylist},
    mornye::{MornyeDownloadJob, MornyeTrackResult},
    library::{Playlist, Track, PlaylistSource},
    playback::QueueItem,
    audio::{EqualizerBand, EqualizerPreset, PlaybackState, RepeatMode},
    settings::{AppSettings, DownloadQuality},
    extensions::{ExtensionInfo, ExtensionSettings},
    sidecar::SidecarStatus,
};

/// Spotify Auth Commands

#[tauri::command]
async fn spotify_login(window: Window, state: State<'_, AppState>) -> Result<Value> {
    let auth_url = state.spotify_auth.start_auth_flow().await?;
    Ok(json!({ "auth_url": auth_url }))
}

#[tauri::command]
async fn spotify_logout(state: State<'_, AppState>) -> Result<()> {
    state.spotify_auth.logout().await
}

#[tauri::command]
async fn spotify_get_auth_status(state: State<'_, AppState>) -> Result<SpotifyAuthState> {
    Ok(state.spotify_auth.get_status().await)
}

#[tauri::command]
async fn spotify_refresh_token(state: State<'_, AppState>) -> Result<()> {
    state.spotify_auth.refresh_access_token().await
}

/// YTMusic Auth Commands

#[tauri::command]
async fn ytmusic_login(state: State<'_, AppState>) -> Result<()> {
    state.ytmusic_auth.start_auth_flow().await
}

#[tauri::command]
async fn ytmusic_logout(state: State<'_, AppState>) -> Result<()> {
    state.ytmusic_auth.logout().await
}

#[tauri::command]
async fn ytmusic_get_auth_status(state: State<'_, AppState>) -> Result<YTMusicAuthState> {
    Ok(state.ytmusic_auth.get_status().await)
}

/// YTMusic Commands

#[tauri::command]
async fn ytmusic_search(
    query: String,
    filter: Option<String>,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<YTMusicSearchResult> {
    state.ytmusic.search(query, filter, limit).await
}

#[tauri::command]
async fn ytmusic_get_track(
    video_id: String,
    state: State<'_, AppState>,
) -> Result<YTMusicTrack> {
    state.ytmusic.get_track(video_id).await
}

#[tauri::command]
async fn ytmusic_get_album(
    browse_id: String,
    state: State<'_, AppState>,
) -> Result<YTMusicAlbum> {
    state.ytmusic.get_album(browse_id).await
}

#[tauri::command]
async fn ytmusic_get_artist(
    browse_id: String,
    state: State<'_, AppState>,
) -> Result<YTMusicArtist> {
    state.ytmusic.get_artist(browse_id).await
}

#[tauri::command]
async fn ytmusic_get_playlist(
    browse_id: String,
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<YTMusicPlaylist> {
    state.ytmusic.get_playlist(browse_id, limit).await
}

#[tauri::command]
async fn ytmusic_get_home(state: State<'_, AppState>) -> Result<Value> {
    state.ytmusic.get_home().await
}

#[tauri::command]
async fn ytmusic_get_watch_next(
    video_id: String,
    state: State<'_, AppState>,
) -> Result<Value> {
    state.ytmusic.get_watch_next(video_id).await
}

/// Mornye Commands

#[tauri::command]
async fn mornye_start(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    state.mornye_sidecar.start(&app).await
}

#[tauri::command]
async fn mornye_stop(state: State<'_, AppState>) -> Result<()> {
    state.mornye_sidecar.stop().await
}

#[tauri::command]
async fn mornye_status(state: State<'_, AppState>) -> Result<SidecarStatus> {
    state.mornye_sidecar.get_status().await
}

#[tauri::command]
async fn mornye_download(
    url: String,
    quality: Option<String>,
    state: State<'_, AppState>,
) -> Result<String> {
    state.mornye.download(url, quality.unwrap_or_else(|| "LOSSLESS".to_string())).await
}

#[tauri::command]
async fn mornye_download_status(
    job_id: String,
    state: State<'_, AppState>,
) -> Result<MornyeDownloadJob> {
    state.mornye.poll_job(job_id).await
}

#[tauri::command]
async fn mornye_search(
    query: String,
    state: State<'_, AppState>,
) -> Result<Value> {
    state.mornye.search_spotify(query).await
}

#[tauri::command]
async fn mornye_resolve_url(
    url: String,
    state: State<'_, AppState>,
) -> Result<Value> {
    state.mornye.resolve_url(url).await
}

#[tauri::command]
async fn mornye_get_history(
    limit: Option<u32>,
    offset: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Value> {
    state.mornye.get_history(limit, offset).await
}

#[tauri::command]
async fn mornye_get_stats(
    year: Option<i32>,
    days: Option<u32>,
    top: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Value> {
    state.mornye.get_stats(year, days, top).await
}

/// Library Commands

#[tauri::command]
async fn library_get_playlists(
    source: Option<String>,
    state: State<'_, AppState>,
) -> Result<Vec<Playlist>> {
    state.library.get_playlists(source.map(|s| s.parse().unwrap())).await
}

#[tauri::command]
async fn library_get_playlist_tracks(
    playlist_id: String,
    state: State<'_, AppState>,
) -> Result<Vec<Track>> {
    state.library.get_playlist_tracks(&playlist_id).await
}

#[tauri::command]
async fn library_create_playlist(
    name: String,
    description: Option<String>,
    is_public: Option<bool>,
    state: State<'_, AppState>,
) -> Result<Playlist> {
    state.library.create_playlist(name, description, is_public.unwrap_or(false)).await
}

#[tauri::command]
async fn library_update_playlist(
    playlist_id: String,
    name: Option<String>,
    description: Option<String>,
    is_public: Option<bool>,
    state: State<'_, AppState>,
) -> Result<Playlist> {
    state.library.update_playlist(&playlist_id, name, description, is_public).await
}

#[tauri::command]
async fn library_delete_playlist(
    playlist_id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    state.library.delete_playlist(&playlist_id).await
}

#[tauri::command]
async fn library_add_tracks(
    playlist_id: String,
    track_uris: Vec<String>,
    state: State<'_, AppState>,
) -> Result<usize> {
    state.library.add_tracks(&playlist_id, track_uris).await
}

#[tauri::command]
async fn library_remove_tracks(
    playlist_id: String,
    track_ids: Vec<String>,
    state: State<'_, AppState>,
) -> Result<usize> {
    state.library.remove_tracks(&playlist_id, track_ids).await
}

#[tauri::command]
async fn library_import_spotify_playlists(
    state: State<'_, AppState>,
) -> Result<usize> {
    state.library.import_spotify_playlists().await
}

#[tauri::command]
async fn library_sync_downloads(
    state: State<'_, AppState>,
) -> Result<usize> {
    state.library.sync_downloads().await
}

#[tauri::command]
async fn library_get_downloaded_tracks(
    state: State<'_, AppState>,
) -> Result<Vec<Track>> {
    state.library.get_downloaded_tracks().await
}

#[tauri::command]
async fn library_get_recently_played(
    limit: Option<u32>,
    state: State<'_, AppState>,
) -> Result<Vec<Track>> {
    state.library.get_recently_played(limit.unwrap_or(50)).await
}

/// Playback Commands

#[tauri::command]
async fn playback_play(
    track_id: Option<String>,
    context_uri: Option<String>,
    state: State<'_, AppState>,
) -> Result<()> {
    state.playback.play(track_id, context_uri).await
}

#[tauri::command]
async fn playback_pause(state: State<'_, AppState>) -> Result<()> {
    state.playback.pause().await
}

#[tauri::command]
async fn playback_stop(state: State<'_, AppState>) -> Result<()> {
    state.playback.stop().await
}

#[tauri::command]
async fn playback_next(state: State<'_, AppState>) -> Result<()> {
    state.playback.next().await
}

#[tauri::command]
async fn playback_previous(state: State<'_, AppState>) -> Result<()> {
    state.playback.previous().await
}

#[tauri::command]
async fn playback_seek(
    position_ms: u64,
    state: State<'_, AppState>,
) -> Result<()> {
    state.playback.seek(position_ms).await
}

#[tauri::command]
async fn playback_set_volume(
    volume: f32,
    state: State<'_, AppState>,
) -> Result<()> {
    state.playback.set_volume(volume.clamp(0.0, 1.0)).await
}

#[tauri::command]
async fn playback_set_repeat(
    mode: RepeatMode,
    state: State<'_, AppState>,
) -> Result<()> {
    state.playback.set_repeat(mode).await
}

#[tauri::command]
async fn playback_set_shuffle(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<()> {
    state.playback.set_shuffle(enabled).await
}

#[tauri::command]
async fn playback_get_queue(state: State<'_, AppState>) -> Result<Vec<QueueItem>> {
    state.playback.get_queue().await
}

#[tauri::command]
async fn playback_add_to_queue(
    track_uri: String,
    position: Option<usize>,
    state: State<'_, AppState>,
) -> Result<()> {
    state.playback.add_to_queue(track_uri, position).await
}

#[tauri::command]
async fn playback_remove_from_queue(
    index: usize,
    state: State<'_, AppState>,
) -> Result<()> {
    state.playback.remove_from_queue(index).await
}

#[tauri::command]
async fn playback_clear_queue(state: State<'_, AppState>) -> Result<()> {
    state.playback.clear_queue().await
}

#[tauri::command]
async fn playback_get_current_track(state: State<'_, AppState>) -> Result<Option<QueueItem>> {
    state.playback.get_current_track().await
}

#[tauri::command]
async fn playback_get_progress(state: State<'_, AppState>) -> Result<PlaybackState> {
    state.playback.get_progress().await
}

/// Audio Commands

#[tauri::command]
async fn audio_get_equalizer(state: State<'_, AppState>) -> Result<Vec<EqualizerBand>> {
    Ok(state.audio.get_equalizer())
}

#[tauri::command]
async fn audio_set_equalizer(
    bands: Vec<EqualizerBand>,
    state: State<'_, AppState>,
) -> Result<()> {
    state.audio.set_equalizer(bands)
}

#[tauri::command]
async fn audio_get_equalizer_presets(state: State<'_, AppState>) -> Result<Vec<EqualizerPreset>> {
    Ok(state.audio.get_presets())
}

#[tauri::command]
async fn audio_set_playback_speed(
    speed: f32,
    state: State<'_, AppState>,
) -> Result<()> {
    state.audio.set_playback_speed(speed.clamp(0.5, 2.0));
    Ok(())
}

#[tauri::command]
async fn audio_toggle_skip_silence(
    enabled: bool,
    state: State<'_, AppState>,
) -> Result<()> {
    state.audio.set_skip_silence(enabled);
    Ok(())
}

/// Settings Commands

#[tauri::command]
async fn settings_get(state: State<'_, AppState>) -> Result<AppSettings> {
    Ok(state.settings.get_all().await)
}

#[tauri::command]
async fn settings_update(
    key: String,
    value: Value,
    state: State<'_, AppState>,
) -> Result<()> {
    state.settings.set(&key, value).await
}

#[tauri::command]
async fn settings_get_download_quality(state: State<'_, AppState>) -> Result<DownloadQuality> {
    Ok(state.settings.get_download_quality().await)
}

#[tauri::command]
async fn settings_set_download_quality(
    quality: DownloadQuality,
    state: State<'_, AppState>,
) -> Result<()> {
    state.settings.set_download_quality(quality).await
}

/// Extensions Commands

#[tauri::command]
async fn extensions_list(state: State<'_, AppState>) -> Result<Vec<ExtensionInfo>> {
    state.extensions.list().await
}

#[tauri::command]
async fn extensions_install(
    path: String,
    state: State<'_, AppState>,
) -> Result<ExtensionInfo> {
    state.extensions.install(&path).await
}

#[tauri::command]
async fn extensions_uninstall(
    id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    state.extensions.uninstall(&id).await
}

#[tauri::command]
async fn extensions_enable(
    id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    state.extensions.enable(&id).await
}

#[tauri::command]
async fn extensions_disable(
    id: String,
    state: State<'_, AppState>,
) -> Result<()> {
    state.extensions.disable(&id).await
}

#[tauri::command]
async fn extensions_get_settings(
    id: String,
    state: State<'_, AppState>,
) -> Result<ExtensionSettings> {
    state.extensions.get_settings(&id).await
}

#[tauri::command]
async fn extensions_update_settings(
    id: String,
    settings: ExtensionSettings,
    state: State<'_, AppState>,
) -> Result<()> {
    state.extensions.update_settings(&id, settings).await
}

/// Sidecar Commands

#[tauri::command]
async fn sidecar_start_mornye(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    state.mornye_sidecar.start(&app).await
}

#[tauri::command]
async fn sidecar_stop_mornye(state: State<'_, AppState>) -> Result<()> {
    state.mornye_sidecar.stop().await
}

#[tauri::command]
async fn sidecar_get_status(state: State<'_, AppState>) -> Result<SidecarStatus> {
    state.mornye_sidecar.get_status().await
}

/// Window Commands

#[tauri::command]
async fn window_minimize(window: Window) -> Result<()> {
    window.minimize()?;
    Ok(())
}

#[tauri::command]
async fn window_maximize(window: Window) -> Result<()> {
    if window.is_maximized()? {
        window.unmaximize()?;
    } else {
        window.maximize()?;
    }
    Ok(())
}

#[tauri::command]
async fn window_close(window: Window) -> Result<()> {
    window.close()?;
    Ok(())
}

#[tauri::command]
async fn window_drag(window: Window) -> Result<()> {
    window.start_dragging()?;
    Ok(())
}