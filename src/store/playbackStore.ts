import { create } from 'zustand'
import { invoke } from '@tauri-apps/api/core'

interface PlaybackState {
  playing: boolean
  positionMs: number
  durationMs: number
  volume: number
  speed: number
  repeatMode: 'off' | 'all' | 'one'
  shuffle: boolean
}

interface QueueItem {
  id: string
  trackId: string
  title: string
  artists: string
  album?: string
  coverUrl?: string
  durationMs: number
  source: string
  sourceUri?: string
  localPath?: string
}

interface PlaybackStore {
  state: PlaybackState
  queue: QueueItem[]
  currentTrack: QueueItem | null
  
  // Actions
  initializePlayback: () => Promise<void>
  play: (trackId?: string, contextUri?: string) => Promise<void>
  pause: () => Promise<void>
  stop: () => Promise<void>
  next: () => Promise<void>
  previous: () => Promise<void>
  seek: (positionMs: number) => Promise<void>
  setVolume: (volume: number) => Promise<void>
  setRepeat: (mode: 'off' | 'all' | 'one') => Promise<void>
  setShuffle: (enabled: boolean) => Promise<void>
  getQueue: () => Promise<void>
  addToQueue: (trackUri: string, position?: number) => Promise<void>
  removeFromQueue: (index: number) => Promise<void>
  clearQueue: () => Promise<void>
  updateProgress: (positionMs: number, durationMs: number) => void
  setPlaying: (playing: boolean) => void
  setCurrentTrack: (track: QueueItem | null) => void
}

export const usePlaybackStore = create<PlaybackStore>((set, get) => ({
  state: {
    playing: false,
    positionMs: 0,
    durationMs: 0,
    volume: 0.8,
    speed: 1.0,
    repeatMode: 'off',
    shuffle: false,
  },
  queue: [],
  currentTrack: null,

  initializePlayback: async () => {
    try {
      const progress = await invoke<PlaybackState>('playback_get_progress')
      set({ state: progress })
      
      const queue = await invoke<QueueItem[]>('playback_get_queue')
      set({ queue })
      
      const current = await invoke<QueueItem | null>('playback_get_current_track')
      set({ currentTrack: current })
    } catch (error) {
      console.error('Failed to initialize playback:', error)
    }
  },

  play: async (trackId, contextUri) => {
    try {
      await invoke('playback_play', { track_id: trackId, context_uri: contextUri })
      set({ state: { ...get().state, playing: true } })
    } catch (error) {
      console.error('Failed to play:', error)
    }
  },

  pause: async () => {
    try {
      await invoke('playback_pause')
      set({ state: { ...get().state, playing: false } })
    } catch (error) {
      console.error('Failed to pause:', error)
    }
  },

  stop: async () => {
    try {
      await invoke('playback_stop')
      set({ 
        state: { ...get().state, playing: false, positionMs: 0 },
        currentTrack: null,
      })
    } catch (error) {
      console.error('Failed to stop:', error)
    }
  },

  next: async () => {
    try {
      await invoke('playback_next')
    } catch (error) {
      console.error('Failed to play next:', error)
    }
  },

  previous: async () => {
    try {
      await invoke('playback_previous')
    } catch (error) {
      console.error('Failed to play previous:', error)
    }
  },

  seek: async (positionMs) => {
    try {
      await invoke('playback_seek', { position_ms: positionMs })
      set({ state: { ...get().state, positionMs } })
    } catch (error) {
      console.error('Failed to seek:', error)
    }
  },

  setVolume: async (volume) => {
    try {
      await invoke('playback_set_volume', { volume })
      set({ state: { ...get().state, volume } })
    } catch (error) {
      console.error('Failed to set volume:', error)
    }
  },

  setRepeat: async (mode) => {
    try {
      await invoke('playback_set_repeat', { mode })
      set({ state: { ...get().state, repeatMode: mode } })
    } catch (error) {
      console.error('Failed to set repeat:', error)
    }
  },

  setShuffle: async (enabled) => {
    try {
      await invoke('playback_set_shuffle', { enabled })
      set({ state: { ...get().state, shuffle: enabled } })
    } catch (error) {
      console.error('Failed to set shuffle:', error)
    }
  },

  getQueue: async () => {
    try {
      const queue = await invoke<QueueItem[]>('playback_get_queue')
      set({ queue })
    } catch (error) {
      console.error('Failed to get queue:', error)
    }
  },

  addToQueue: async (trackUri, position) => {
    try {
      await invoke('playback_add_to_queue', { track_uri: trackUri, position })
      await get().getQueue()
    } catch (error) {
      console.error('Failed to add to queue:', error)
    }
  },

  removeFromQueue: async (index) => {
    try {
      await invoke('playback_remove_from_queue', { index })
      await get().getQueue()
    } catch (error) {
      console.error('Failed to remove from queue:', error)
    }
  },

  clearQueue: async () => {
    try {
      await invoke('playback_clear_queue')
      set({ queue: [], currentTrack: null })
    } catch (error) {
      console.error('Failed to clear queue:', error)
    }
  },

  updateProgress: (positionMs, durationMs) => {
    set({ state: { ...get().state, positionMs, durationMs } })
  },

  setPlaying: (playing) => {
    set({ state: { ...get().state, playing } })
  },

  setCurrentTrack: (track) => {
    set({ currentTrack: track })
  },
}))