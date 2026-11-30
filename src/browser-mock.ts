/**
 * Browser preview shim.
 *
 * The app talks to its Rust backend through Tauri's IPC. Outside Tauri (a plain
 * `vite preview` in a browser) `window.__TAURI_INTERNALS__` does not exist, so
 * the first `invoke()`/`listen()` throws a ReferenceError. Because `App.tsx`
 * calls `listen()` outside its try/catch, that error unmounts React and leaves
 * a black screen.
 *
 * This module installs a minimal `__TAURI_INTERNALS__` with canned responses so
 * the whole UI can be explored in a browser. It does nothing when the real
 * Tauri runtime is present, so the packaged app is unaffected.
 */

const settingsDefaults = {
  spotify_client_id: '',
  spotify_client_secret: '',
  mornye_api_url: 'http://127.0.0.1:8000/api/v1',
  mornye_auto_start: true,
  auto_start_mornye: true,
  download_quality: 'cd',
  download_directory: 'C:/Users/you/Music/Revera',
  download_embed_artwork: true,
  download_create_playlist_folders: true,
  download_organize_by_artist: true,
  crossfade_duration: 5.0,
  gapless_playback: true,
  normalization: true,
  equalizer_enabled: false,
  equalizer_preset: 'Flat',
  skip_silence: false,
  playback_speed: 1.0,
  theme: 'dark',
  language: 'es',
  compact_mode: false,
  show_lyrics: true,
  show_visualizer: false,
  auto_import_spotify: true,
  sync_on_startup: true,
  monitor_downloads: true,
  log_level: 'info',
  enable_telemetry: false,
  check_updates: true,
}

const idlePlayback = {
  playing: false,
  position_ms: 0,
  duration_ms: 0,
  volume: 0.8,
  speed: 1.0,
  repeat_mode: 'off',
  shuffle: false,
}

const signedOutSpotify = {
  authenticated: false,
  user_id: null,
  display_name: null,
  email: null,
  product: null,
  expires_at: null,
  scopes: [],
}

const signedOutYtmusic = {
  authenticated: false,
  cookies: null,
  expires_at: null,
}

const idleSidecar = {
  running: false,
  pid: null,
  port: 8000,
  url: 'http://127.0.0.1:8000',
  health: null,
  error: null,
}

function nowIso(): string {
  return new Date().toISOString()
}

/** Demo folders, with the demo playlists filed inside them. */
const DEMO_FOLDERS = [
  { id: 'f1', name: 'Para trabajar', createdAt: nowIso(), updatedAt: nowIso() },
  { id: 'f2', name: 'Finde', createdAt: nowIso(), updatedAt: nowIso() },
]

/** Which folder each demo playlist lives in. */
const DEMO_FOLDER_OF: Record<string, string> = {
  'demo-1': 'f1',
  'demo-2': 'f2',
}

/**
 * A tiny fixture catalogue so the browser preview has something to show.
 * Every entry is made up; `demoSearch` filters it by the query so the UI
 * behaves like a real search. The Rust backend replaces all of this.
 */
const DEMO_TRACKS = [
  { id: 't1', name: 'Blinding Lights', artists: 'The Weeknd', album: 'After Hours', durationMs: 200040 },
  { id: 't2', name: 'Radioactive', artists: 'Imagine Dragons', album: 'Night Visions', durationMs: 187320 },
  { id: 't3', name: 'Radiate', artists: 'Boards of Canada', album: 'Geogaddi', durationMs: 241000 },
  { id: 't4', name: 'Midnight City', artists: 'M83', album: 'Hurry Up, We\'re Dreaming', durationMs: 244000 },
  { id: 't5', name: 'Nightcall', artists: 'Kavinsky', album: 'OutRun', durationMs: 253000 },
  { id: 't6', name: 'Starboy', artists: 'The Weeknd, Daft Punk', album: 'Starboy', durationMs: 230453 },
  { id: 't7', name: 'Green Light', artists: 'Lorde', album: 'Melodrama', durationMs: 234000 },
  { id: 't8', name: 'Redbone', artists: 'Childish Gambino', album: 'Awaken, My Love!', durationMs: 327000 },
]
const DEMO_ALBUMS = [
  { id: 'a1', name: 'After Hours', artists: 'The Weeknd' },
  { id: 'a2', name: 'Night Visions', artists: 'Imagine Dragons' },
  { id: 'a3', name: 'Random Access Memories', artists: 'Daft Punk' },
  { id: 'a4', name: 'Currents', artists: 'Tame Impala' },
]
const DEMO_ARTISTS = [
  { id: 'ar1', name: 'The Weeknd' },
  { id: 'ar2', name: 'Radiohead' },
  { id: 'ar3', name: 'Daft Punk' },
  { id: 'ar4', name: 'Tame Impala' },
  { id: 'ar5', name: 'Raleigh Ritchie' },
]
const DEMO_PLAYLISTS = [
  { id: 'p1', name: 'Descubrimiento semanal', artists: 'Para ti' },
  { id: 'p2', name: 'Radar de novedades', artists: 'Nuevas canciones' },
  { id: 'p3', name: 'Ritmo nocturno', artists: 'Selección editorial' },
]

function demoSearch(q: string) {
  const needle = (q || '').trim().toLowerCase()
  const hit = (haystack: string) => !needle || haystack.toLowerCase().includes(needle)
  return {
    tracks: DEMO_TRACKS.filter((t) => hit(t.name) || hit(t.artists) || hit(t.album)),
    albums: DEMO_ALBUMS.filter((a) => hit(a.name) || hit(a.artists)),
    artists: DEMO_ARTISTS.filter((a) => hit(a.name)),
    playlists: DEMO_PLAYLISTS.filter((p) => hit(p.name)),
    videos: [],
  }
}

/** Responses keyed by command name. Unknown commands resolve to null. */
function mockResponse(cmd: string, args: Record<string, unknown>): unknown {
  switch (cmd) {
    case 'settings_get':
      return { ...settingsDefaults }

    case 'settings_update':
    case 'settings_set_download_quality':
    case 'settings_reset_to_defaults':
      return null

    case 'spotify_get_auth_status':
      return { ...signedOutSpotify }

    case 'spotify_login':
      // A real login opens Google in a WebView; in the browser we just point at it.
      return {
        auth_url:
          'https://accounts.spotify.com/authorize?client_id=DEMO&response_type=code&redirect_uri=http%3A%2F%2F127.0.0.1%3A8888%2Fcallback',
      }

    case 'spotify_logout':
    case 'spotify_refresh_token':
    case 'spotify_handle_callback':
      return null

    case 'ytmusic_get_auth_status':
      return { ...signedOutYtmusic }

    case 'ytmusic_login':
    case 'ytmusic_logout':
      return null

    case 'ytmusic_search':
      return demoSearch((args.query as string) ?? '')

    case 'ytmusic_get_home':
    case 'ytmusic_get_watch_next':
      return {}

    case 'mornye_search':
      return demoSearch((args.query as string) ?? '')

    case 'mornye_status':
    case 'mornye_start':
    case 'mornye_stop':
      return { ...idleSidecar }

    case 'mornye_download':
      return `demo-job-${Date.now().toString(36)}`

    case 'mornye_download_status':
    case 'mornye_resolve_url':
    case 'mornye_get_history':
    case 'mornye_get_stats':
      return null

    case 'library_get_playlists':
      return [
        {
          id: 'demo-1',
          name: 'Descubrimiento semanal',
          description: 'Lista de demostración',
          source: 'spotify',
          source_id: 'demo-1',
          cover_url: null,
          track_count: 12,
          is_public: true,
          is_collaborative: false,
          owner_id: null,
          synced_at: nowIso(),
          folder_id: DEMO_FOLDER_OF['demo-1'] ?? null,
          created_at: nowIso(),
          updated_at: nowIso(),
        },
        {
          id: 'demo-2',
          name: 'Favoritas',
          description: null,
          source: 'local',
          source_id: 'demo-2',
          cover_url: null,
          track_count: 4,
          is_public: false,
          is_collaborative: false,
          owner_id: null,
          synced_at: null,
          folder_id: DEMO_FOLDER_OF['demo-2'] ?? null,
          created_at: nowIso(),
          updated_at: nowIso(),
        },
        {
          id: 'demo-3',
          name: 'Sin carpeta',
          description: 'En la raíz, sin agrupar',
          source: 'local',
          source_id: 'demo-3',
          cover_url: null,
          track_count: 7,
          is_public: false,
          is_collaborative: false,
          owner_id: null,
          synced_at: null,
          folder_id: null,
          created_at: nowIso(),
          updated_at: nowIso(),
        },
      ]

    case 'library_get_folders':
      return DEMO_FOLDERS.map((f) => ({ ...f }))

    case 'library_create_folder':
      return {
        id: `folder-${Date.now().toString(36)}`,
        name: (args.name as string) ?? 'Nueva carpeta',
        createdAt: nowIso(),
        updatedAt: nowIso(),
      }

    case 'library_rename_folder':
    case 'library_delete_folder':
    case 'library_move_playlist':
      return null

    case 'library_get_playlist_tracks':
    case 'library_get_downloaded_tracks':
    case 'library_get_recently_played':
      return []

    case 'library_create_playlist':
      return {
        id: `demo-${Date.now().toString(36)}`,
        name: (args.name as string) ?? 'Nueva playlist',
        description: (args.description as string) ?? null,
        source: 'local',
        source_id: `demo-${Date.now().toString(36)}`,
        cover_url: null,
        track_count: 0,
        is_public: Boolean(args.is_public),
        is_collaborative: false,
        owner_id: null,
        synced_at: null,
        created_at: nowIso(),
        updated_at: nowIso(),
      }

    case 'library_update_playlist':
      return {
        id: (args.playlist_id as string) ?? 'demo',
        name: (args.name as string) ?? 'Playlist',
        description: (args.description as string) ?? null,
        source: 'local',
        source_id: (args.playlist_id as string) ?? 'demo',
        cover_url: null,
        track_count: 0,
        is_public: Boolean(args.is_public),
        is_collaborative: false,
        owner_id: null,
        synced_at: null,
        created_at: nowIso(),
        updated_at: nowIso(),
      }

    case 'library_delete_playlist':
    case 'library_import_spotify_playlists':
    case 'library_sync_downloads':
      return null

    case 'playback_get_progress':
      return { ...idlePlayback }

    case 'playback_get_queue':
      return []

    case 'playback_get_current_track':
      return null

    case 'playback_play':
    case 'playback_pause':
    case 'playback_stop':
    case 'playback_next':
    case 'playback_previous':
    case 'playback_seek':
    case 'playback_set_volume':
    case 'playback_set_repeat':
    case 'playback_set_shuffle':
    case 'playback_add_to_queue':
    case 'playback_remove_from_queue':
    case 'playback_clear_queue':
      return null

    case 'audio_get_equalizer':
      return []

    case 'audio_get_equalizer_presets':
      return []

    case 'audio_set_equalizer':
    case 'audio_set_playback_speed':
    case 'audio_toggle_skip_silence':
      return null

    case 'extensions_list':
      return []

    case 'extensions_get_settings':
      return { values: {} }

    case 'extensions_install':
    case 'extensions_uninstall':
    case 'extensions_enable':
    case 'extensions_disable':
    case 'extensions_update_settings':
      return null

    case 'sidecar_get_status':
    case 'sidecar_start_mornye':
    case 'sidecar_stop_mornye':
      return { ...idleSidecar }

    case 'window_minimize':
    case 'window_maximize':
    case 'window_close':
    case 'window_drag':
      return null

    default:
      return null
  }
}

export function installBrowserMock(): void {
  if (typeof window === 'undefined') return
  // Never shadow the real runtime: inside the packaged app this is a no-op.
  if ((window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__) return

  const w = window as unknown as {
    __TAURI_INTERNALS__: {
      invoke: (cmd: string, args?: Record<string, unknown>, options?: unknown) => Promise<unknown>
      transformCallback: (cb: unknown, once?: boolean) => number
      unregisterCallback: (id: number) => void
      convertFileSrc: (path: string, protocol?: string) => string
      runCallback: (id: number, data: unknown) => void
    }
  }

  let nextCallbackId = 1
  const callbacks = new Map<number, (data: unknown) => void>()

  w.__TAURI_INTERNALS__ = {
    async invoke(cmd, args = {}, _options) {
      // Small delay so loading states behave like a real round-trip.
      await new Promise((r) => setTimeout(r, 60))
      try {
        return mockResponse(cmd, args as Record<string, unknown>)
      } catch (e) {
        // Mirror Tauri: reject rather than throw synchronously.
        return Promise.reject(e)
      }
    },
    transformCallback(cb, _once) {
      const id = nextCallbackId++
      callbacks.set(id, cb as (data: unknown) => void)
      return id
    },
    unregisterCallback(id) {
      callbacks.delete(id)
    },
    convertFileSrc(path) {
      return path
    },
    runCallback(id, data) {
      const cb = callbacks.get(id)
      if (cb) cb(data)
    },
  }

  // eslint-disable-next-line no-console
  console.info(
    '[browser-mock] Tauri IPC mock instalado: la UI es navegable, pero los datos son de demostración.',
  )
}