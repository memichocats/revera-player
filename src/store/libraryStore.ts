import { create } from 'zustand'
import { invoke } from '@tauri-apps/api/core'

export interface Playlist {
  id: string
  name: string
  description?: string
  source: string
  sourceId: string
  coverUrl?: string
  trackCount: number
  isPublic: boolean
  isCollaborative: boolean
  ownerId?: string
  syncedAt?: string
  createdAt: string
  updatedAt: string
  /** Folder this playlist sits in; undefined means it is at the root. */
  folderId?: string
}

/** A user-made folder grouping playlists. */
export interface Folder {
  id: string
  name: string
  createdAt: string
  updatedAt: string
}

export interface Track {
  id: string
  playlistId?: string
  position?: number
  title: string
  artists: string
  album?: string
  albumId?: string
  durationMs: number
  isrc?: string
  source: string
  sourceId: string
  sourceUri?: string
  coverUrl?: string
  localPath?: string
  quality?: string
  bitDepth?: number
  sampleRate?: number
  fileSize?: number
  downloadedAt?: string
  playCount: number
  lastPlayedAt?: string
  createdAt: string
  updatedAt: string
}

// ---------------------------------------------------------------------------
// Wire format from the Rust backend.
// The Rust structs (src-tauri/src/database.rs) have no serde(rename_all), so
// serde emits the field names exactly as declared: snake_case.
// ---------------------------------------------------------------------------

export interface PlaylistWire {
  id: string
  name: string
  description: string | null
  source: string
  source_id: string
  cover_url: string | null
  track_count: number
  is_public: boolean
  is_collaborative: boolean
  owner_id: string | null
  synced_at: string | null
  folder_id?: string | null
  created_at: string
  updated_at: string
}

export interface TrackWire {
  id: string
  playlist_id: string | null
  position: number | null
  title: string
  artists: string
  album: string | null
  album_id: string | null
  duration_ms: number
  isrc: string | null
  source: string
  source_id: string
  source_uri: string | null
  cover_url: string | null
  local_path: string | null
  quality: string | null
  bit_depth: number | null
  sample_rate: number | null
  file_size: number | null
  downloaded_at: string | null
  play_count: number
  last_played_at: string | null
  created_at: string
  updated_at: string
}

export function toPlaylist(w: PlaylistWire): Playlist {
  return {
    id: w.id,
    name: w.name,
    description: w.description ?? undefined,
    source: w.source,
    sourceId: w.source_id,
    coverUrl: w.cover_url ?? undefined,
    trackCount: w.track_count,
    isPublic: w.is_public,
    isCollaborative: w.is_collaborative,
    ownerId: w.owner_id ?? undefined,
    syncedAt: w.synced_at ?? undefined,
    createdAt: w.created_at,
    updatedAt: w.updated_at,
    folderId: w.folder_id ?? undefined,
  }
}

export function toTrack(w: TrackWire): Track {
  return {
    id: w.id,
    playlistId: w.playlist_id ?? undefined,
    position: w.position ?? undefined,
    title: w.title,
    artists: w.artists,
    album: w.album ?? undefined,
    albumId: w.album_id ?? undefined,
    durationMs: w.duration_ms,
    isrc: w.isrc ?? undefined,
    source: w.source,
    sourceId: w.source_id,
    sourceUri: w.source_uri ?? undefined,
    coverUrl: w.cover_url ?? undefined,
    localPath: w.local_path ?? undefined,
    quality: w.quality ?? undefined,
    bitDepth: w.bit_depth ?? undefined,
    sampleRate: w.sample_rate ?? undefined,
    fileSize: w.file_size ?? undefined,
    downloadedAt: w.downloaded_at ?? undefined,
    playCount: w.play_count,
    lastPlayedAt: w.last_played_at ?? undefined,
    createdAt: w.created_at,
    updatedAt: w.updated_at,
  }
}

interface LibraryStore {
  playlists: Playlist[]
  folders: Folder[]
  currentPlaylistTracks: Track[]
  downloadedTracks: Track[]
  recentlyPlayed: Track[]
  loading: boolean
  error: string | null

  loadLibrary: () => Promise<void>
  getPlaylists: (source?: string) => Promise<void>
  getPlaylistTracks: (playlistId: string) => Promise<void>
  createPlaylist: (name: string, description?: string, isPublic?: boolean, folderId?: string) => Promise<Playlist>
  updatePlaylist: (playlistId: string, name?: string, description?: string, isPublic?: boolean) => Promise<Playlist>
  deletePlaylist: (playlistId: string) => Promise<void>
  importSpotifyPlaylists: () => Promise<void>
  syncDownloads: () => Promise<void>
  getDownloadedTracks: () => Promise<void>
  getRecentlyPlayed: (limit?: number) => Promise<void>
  queueDownload: (track: Track, quality: string) => Promise<string>

  getFolders: () => Promise<void>
  createFolder: (name: string) => Promise<Folder>
  renameFolder: (folderId: string, name: string) => Promise<void>
  deleteFolder: (folderId: string) => Promise<void>
  movePlaylistToFolder: (playlistId: string, folderId?: string) => Promise<void>
}

export const useLibraryStore = create<LibraryStore>((set, get) => ({
  playlists: [],
  folders: [],
  currentPlaylistTracks: [],
  downloadedTracks: [],
  recentlyPlayed: [],
  loading: false,
  error: null,

  loadLibrary: async () => {
    set({ loading: true, error: null })
    try {
      await get().getPlaylists()
      await get().getDownloadedTracks()
      await get().getRecentlyPlayed()
    } catch (error) {
      set({ error: 'Failed to load library' })
      console.error('Failed to load library:', error)
    } finally {
      set({ loading: false })
    }
  },

  getPlaylists: async (source) => {
    try {
      const wire = await invoke<PlaylistWire[]>('library_get_playlists', { source })
      set({ playlists: wire.map(toPlaylist) })
    } catch (error) {
      console.error('Failed to get playlists:', error)
    }
  },

  getPlaylistTracks: async (playlistId) => {
    try {
      const wire = await invoke<TrackWire[]>('library_get_playlist_tracks', { playlist_id: playlistId })
      set({ currentPlaylistTracks: wire.map(toTrack) })
    } catch (error) {
      console.error('Failed to get playlist tracks:', error)
    }
  },

  createPlaylist: async (name, description, isPublic) => {
    try {
      const playlist = toPlaylist(await invoke<PlaylistWire>('library_create_playlist', { name, description, is_public: isPublic }))
      set({ playlists: [...get().playlists, playlist] })
      return playlist
    } catch (error) {
      console.error('Failed to create playlist:', error)
      throw error
    }
  },

  updatePlaylist: async (playlistId, name, description, isPublic) => {
    try {
      const playlist = toPlaylist(await invoke<PlaylistWire>('library_update_playlist', { playlist_id: playlistId, name, description, is_public: isPublic }))
      set({ playlists: get().playlists.map(p => p.id === playlistId ? playlist : p) })
      return playlist
    } catch (error) {
      console.error('Failed to update playlist:', error)
      throw error
    }
  },

  deletePlaylist: async (playlistId) => {
    try {
      await invoke('library_delete_playlist', { playlist_id: playlistId })
      set({ playlists: get().playlists.filter(p => p.id !== playlistId) })
    } catch (error) {
      console.error('Failed to delete playlist:', error)
    }
  },

  importSpotifyPlaylists: async () => {
    try {
      await invoke('library_import_spotify_playlists')
      await get().getPlaylists()
    } catch (error) {
      console.error('Failed to import Spotify playlists:', error)
    }
  },

  syncDownloads: async () => {
    try {
      await invoke('library_sync_downloads')
      await get().getDownloadedTracks()
    } catch (error) {
      console.error('Failed to sync downloads:', error)
    }
  },

  getDownloadedTracks: async () => {
    try {
      const tracks = (await invoke<TrackWire[]>('library_get_downloaded_tracks')).map(toTrack)
      set({ downloadedTracks: tracks })
    } catch (error) {
      console.error('Failed to get downloaded tracks:', error)
    }
  },

  getRecentlyPlayed: async (limit = 50) => {
    try {
      const tracks = (await invoke<TrackWire[]>('library_get_recently_played', { limit })).map(toTrack)
      set({ recentlyPlayed: tracks })
    } catch (error) {
      console.error('Failed to get recently played:', error)
    }
  },

  getFolders: async () => {
    try {
      const folders = await invoke<Folder[]>('library_get_folders')
      set({ folders })
    } catch (error) {
      console.error('Failed to get folders:', error)
    }
  },

  createFolder: async (name) => {
    try {
      const folder = await invoke<Folder>('library_create_folder', { name })
      set({ folders: [...get().folders, folder] })
      return folder
    } catch (error) {
      console.error('Failed to create folder:', error)
      throw error
    }
  },

  renameFolder: async (folderId, name) => {
    try {
      await invoke('library_rename_folder', { folder_id: folderId, name })
      set({
        folders: get().folders.map((f) => (f.id === folderId ? { ...f, name, updatedAt: new Date().toISOString() } : f)),
      })
    } catch (error) {
      console.error('Failed to rename folder:', error)
      throw error
    }
  },

  deleteFolder: async (folderId) => {
    try {
      // Playlists inside move back to the root rather than being deleted.
      await invoke('library_delete_folder', { folder_id: folderId })
      set({
        folders: get().folders.filter((f) => f.id !== folderId),
        playlists: get().playlists.map((p) => (p.folderId === folderId ? { ...p, folderId: undefined } : p)),
      })
    } catch (error) {
      console.error('Failed to delete folder:', error)
      throw error
    }
  },

  movePlaylistToFolder: async (playlistId, folderId) => {
    try {
      await invoke('library_move_playlist', { playlist_id: playlistId, folder_id: folderId ?? null })
      set({
        playlists: get().playlists.map((p) => (p.id === playlistId ? { ...p, folderId } : p)),
      })
    } catch (error) {
      console.error('Failed to move playlist:', error)
      throw error
    }
  },

  queueDownload: async (track, quality) => {
    try {
      const jobId = await invoke<string>('mornye_download', { url: track.sourceUri || '', quality })
      return jobId
    } catch (error) {
      console.error('Failed to queue download:', error)
      throw error
    }
  },
}))