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

interface LibraryStore {
  playlists: Playlist[]
  currentPlaylistTracks: Track[]
  downloadedTracks: Track[]
  recentlyPlayed: Track[]
  loading: boolean
  error: string | null

  loadLibrary: () => Promise<void>
  getPlaylists: (source?: string) => Promise<void>
  getPlaylistTracks: (playlistId: string) => Promise<void>
  createPlaylist: (name: string, description?: string, isPublic?: boolean) => Promise<Playlist>
  updatePlaylist: (playlistId: string, name?: string, description?: string, isPublic?: boolean) => Promise<Playlist>
  deletePlaylist: (playlistId: string) => Promise<void>
  importSpotifyPlaylists: () => Promise<void>
  syncDownloads: () => Promise<void>
  getDownloadedTracks: () => Promise<void>
  getRecentlyPlayed: (limit?: number) => Promise<void>
  queueDownload: (track: Track, quality: string) => Promise<string>
}

export const useLibraryStore = create<LibraryStore>((set, get) => ({
  playlists: [],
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
      const playlists = await invoke<Playlist[]>('library_get_playlists', { source })
      set({ playlists })
    } catch (error) {
      console.error('Failed to get playlists:', error)
    }
  },

  getPlaylistTracks: async (playlistId) => {
    try {
      const tracks = await invoke<Track[]>('library_get_playlist_tracks', { playlist_id: playlistId })
      set({ currentPlaylistTracks: tracks })
    } catch (error) {
      console.error('Failed to get playlist tracks:', error)
    }
  },

  createPlaylist: async (name, description, isPublic) => {
    try {
      const playlist = await invoke<Playlist>('library_create_playlist', { name, description, is_public: isPublic })
      set({ playlists: [...get().playlists, playlist] })
      return playlist
    } catch (error) {
      console.error('Failed to create playlist:', error)
      throw error
    }
  },

  updatePlaylist: async (playlistId, name, description, isPublic) => {
    try {
      const playlist = await invoke<Playlist>('library_update_playlist', { playlist_id: playlistId, name, description, is_public: isPublic })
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
      const tracks = await invoke<Track[]>('library_get_downloaded_tracks')
      set({ downloadedTracks: tracks })
    } catch (error) {
      console.error('Failed to get downloaded tracks:', error)
    }
  },

  getRecentlyPlayed: async (limit = 50) => {
    try {
      const tracks = await invoke<Track[]>('library_get_recently_played', { limit })
      set({ recentlyPlayed: tracks })
    } catch (error) {
      console.error('Failed to get recently played:', error)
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