//! Revera Player - Main entry point
//!
//! A Spotify-centric music player with YouTube Music integration
//! and lossless downloads via Mornye.

#![cfg_attr(
  all(not(debug_assertions), target_os = "windows"),
  windows_subsystem = "windows"
)]

mod commands;
mod database;
mod audio;
mod spotify_auth;
mod ytmusic_auth;
mod ytmusic;
mod mornye;
mod extensions;
mod sidecar;
mod settings;
mod library;
mod playback;
mod error;

use std::sync::Arc;
use parking_lot::Mutex;
use tauri::{Manager, State, AppHandle, WindowEvent};
use tauri_plugin_log::{Target, TargetKind};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};
use crate::ytmusic_auth::YTMusicAuthState;

use commands::*;
use database::Database;
use audio::AudioEngine;
use spotify_auth::SpotifyAuth;
use ytmusic_auth::YTMusicAuth;
use ytmusic::YTMusicClient;
use mornye::MornyeClient;
use extensions::ExtensionHost;
use sidecar::MornyeSidecar;
use settings::Settings;
use library::LibraryManager;
use playback::PlaybackController;
use error::Result;
pub use error::Error;

/// Application state shared across all commands
pub struct AppState {
    pub db: Arc<Database>,
    pub audio: Arc<AudioEngine>,
    pub spotify_auth: SpotifyAuth,
    pub ytmusic_auth: YTMusicAuth,
    pub ytmusic: YTMusicClient,
    pub mornye: MornyeClient,
    pub extensions: ExtensionHost,
    pub mornye_sidecar: MornyeSidecar,
    pub settings: Arc<Settings>,
    pub library: LibraryManager,
    pub playback: PlaybackController,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::from_default_env())
        .with(tracing_subscriber::fmt::layer())
        .init();

    tauri::Builder::default()
        .plugin(tauri_plugin_log::Builder::default()
            .targets([
                Target::new(TargetKind::Stdout),
                Target::new(TargetKind::LogDir { file_name: Some("revera-player".to_string()) }),
                Target::new(TargetKind::Webview),
            ])
            .build())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_positioner::init())
        .setup(|app| {
            let handle = app.handle().clone();

            // Tauri's `setup` closure is not async: drive the async init explicitly.
            tauri::async_runtime::block_on(async {
                // Initialize application state
                let state = initialize_app_state(&handle).await?;

                // Store state
                handle.manage(state);

                // Start background services
                start_background_services(&handle).await?;

                Ok::<(), crate::Error>(())
            })?;

            // Setup window event handlers
            setup_window_handlers(&handle);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Auth commands
            spotify_login,
            spotify_logout,
            spotify_get_auth_status,
            spotify_refresh_token,
            
            // YTMusic Auth commands
            ytmusic_login,
            ytmusic_logout,
            ytmusic_get_auth_status,
            
            // YTMusic commands
            ytmusic_search,
            ytmusic_get_track,
            ytmusic_get_album,
            ytmusic_get_artist,
            ytmusic_get_playlist,
            ytmusic_get_home,
            ytmusic_get_watch_next,
            
            // Mornye commands
            mornye_start,
            mornye_stop,
            mornye_status,
            mornye_download,
            mornye_download_status,
            mornye_search,
            mornye_resolve_url,
            mornye_get_history,
            mornye_get_stats,
            
            // Library commands
            library_get_playlists,
            library_get_playlist_tracks,
            library_create_playlist,
            library_update_playlist,
            library_delete_playlist,
            library_add_tracks,
            library_remove_tracks,
            library_import_spotify_playlists,
            library_sync_downloads,
            library_get_downloaded_tracks,
            library_get_recently_played,
            
            // Playback commands
            playback_play,
            playback_pause,
            playback_stop,
            playback_next,
            playback_previous,
            playback_seek,
            playback_set_volume,
            playback_set_repeat,
            playback_set_shuffle,
            playback_get_queue,
            playback_add_to_queue,
            playback_remove_from_queue,
            playback_clear_queue,
            playback_get_current_track,
            playback_get_progress,
            
            // Audio commands
            audio_get_equalizer,
            audio_set_equalizer,
            audio_get_equalizer_presets,
            audio_set_playback_speed,
            audio_toggle_skip_silence,
            
            // Settings commands
            settings_get,
            settings_update,
            settings_get_download_quality,
            settings_set_download_quality,
            
            // Extensions commands
            extensions_list,
            extensions_install,
            extensions_uninstall,
            extensions_enable,
            extensions_disable,
            extensions_get_settings,
            extensions_update_settings,
            
            // Sidecar commands
            sidecar_start_mornye,
            sidecar_stop_mornye,
            sidecar_get_status,
            
            // Window commands
            window_minimize,
            window_maximize,
            window_close,
            window_drag,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    Ok(())
}

/// Initialize all application state components
async fn initialize_app_state(handle: &AppHandle) -> Result<AppState> {
    let app_dir = handle.path().app_data_dir()?;
    std::fs::create_dir_all(&app_dir)?;
    
    // Database
    let db_path = app_dir.join("revera.db");
    let db = Database::new(&db_path).await?;
    let db_arc = Arc::new(db);
    
    // Settings
    let settings = Settings::load(db_arc.clone(), &app_dir).await?;
    let settings_arc = Arc::new(settings);
    
    // Audio engine
    let audio = AudioEngine::new()?;
    let audio_arc = Arc::new(audio);
    
    // Spotify auth
    let (spotify_client_id, spotify_client_secret) = settings_arc.spotify_credentials().await;
    let spotify_auth = SpotifyAuth::new(
        handle.clone(),
        db_arc.clone(),
        spotify_client_id,
        spotify_client_secret,
    )?;
    
    // Shared cookie storage for YTMusic
    let ytmusic_cookies: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    
    // YTMusic auth (embedded WebView sign-in)
    let ytmusic_auth = YTMusicAuth::new(handle.clone(), db_arc.clone(), ytmusic_cookies.clone());
    ytmusic_auth.load_saved_cookies().await?;
    
    // Load initial cookies into shared storage
    if let Some(cookies) = ytmusic_auth.get_cookie_header().await? {
        *ytmusic_cookies.lock() = Some(cookies);
    }
    
    // YTMusic client with dynamic cookie provider
    // YTMusicClient owns the shared cookie storage directly (parking_lot Mutex, sync lock).
    let ytmusic = YTMusicClient::new(ytmusic_cookies.clone())?;
    
    // Mornye client (will connect to sidecar)
    let mornye = MornyeClient::new("http://127.0.0.1:8000/api/v1".to_string());
    
    // Extension host
    let extensions = ExtensionHost::new(db_arc.clone(), &app_dir).await?;
    
    // Mornye sidecar
    let mornye_sidecar = MornyeSidecar::new(8000);
    
    // Library manager (takes the Mornye client behind an Arc)
    let library = LibraryManager::new(db_arc.clone(), Arc::new(mornye.clone()), settings_arc.clone());

    // Playback controller (takes the library behind an Arc)
    let playback = PlaybackController::new(
        audio_arc.clone(),
        Arc::new(library.clone()),
        settings_arc.clone(),
    );
    
    Ok(AppState {
        db: db_arc,
        audio: audio_arc,
        spotify_auth,
        ytmusic_auth,
        ytmusic,
        mornye,
        extensions,
        mornye_sidecar,
        settings: settings_arc,
        library,
        playback,
    })
}

/// Start background services
async fn start_background_services(handle: &AppHandle) -> Result<()> {
    // Start Mornye sidecar if configured
    let state: State<'_, AppState> = handle.state();
    if state.settings.auto_start_mornye().await {
        state.mornye_sidecar.start(handle).await?;
        // Wait for Mornye to be ready
        tokio::time::sleep(tokio::time::Duration::from_secs(2)).await;
    }
    
    // Load extensions
    state.extensions.load_all().await?;
    
    // Restore playback session
    state.playback.restore_session().await?;
    
    Ok(())
}

/// Setup window event handlers
fn setup_window_handlers(handle: &AppHandle) {
    let handle = handle.clone();
    tauri::async_runtime::spawn(async move {
        if let Some(window) = handle.get_webview_window("main") {
            // `window` is moved into the closure, so clone it for the handler.
            let window_for_event = window.clone();
            let _ = window.on_window_event(move |event| {
                if let WindowEvent::CloseRequested { api, .. } = event {
                    // Hide to tray instead of closing
                    api.prevent_close();
                    let _ = window_for_event.hide();
                }
            });
        }
    });
}