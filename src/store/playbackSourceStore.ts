import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import { DEFAULT_SOURCE, PlaybackSourceId } from '../playbackSources'

interface PlaybackSourceStore {
  /** Which engine plays what the user asks for. */
  source: PlaybackSourceId
  setSource: (id: PlaybackSourceId) => void
}

/**
 * Persisted locally so the choice survives a restart, as Revera keeps it in
 * Ajustes. The engine behind each id lives in Rust; this only records the pick.
 */
export const usePlaybackSourceStore = create<PlaybackSourceStore>()(
  persist(
    (set) => ({
      source: DEFAULT_SOURCE,
      setSource: (id) => set({ source: id }),
    }),
    {
      name: 'playback-source',
      partialize: (state) => ({ source: state.source }),
    },
  ),
)