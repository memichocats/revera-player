import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import { invoke } from '@tauri-apps/api/core'

export type DownloadQuality = 'hi-res' | 'cd' | 'small' | 'mp3_320' | 'mp3_256' | 'mp3_128'
export type Theme = 'light' | 'dark' | 'system'

export interface AppSettings {
  // Spotify
  spotifyClientId: string
  spotifyClientSecret: string
  
  // Mornye
  mornyeApiUrl: string
  mornyeAutoStart: boolean
  autoStartMornye: boolean
  
  // Downloads
  downloadQuality: DownloadQuality
  downloadDirectory: string
  downloadEmbedArtwork: boolean
  downloadCreatePlaylistFolders: boolean
  downloadOrganizeByArtist: boolean
  
  // Playback
  crossfadeDuration: number
  gaplessPlayback: boolean
  normalization: boolean
  equalizerEnabled: boolean
  equalizerPreset: string
  skipSilence: boolean
  playbackSpeed: number
  
  // UI
  theme: Theme
  language: string
  compactMode: boolean
  showLyrics: boolean
  showVisualizer: boolean
  
  // Library
  autoImportSpotify: boolean
  syncOnStartup: boolean
  monitorDownloads: boolean
  
  // Advanced
  logLevel: string
  enableTelemetry: boolean
  checkUpdates: boolean
}

interface SettingsStore {
  settings: AppSettings
  loading: boolean
  
  loadSettings: () => Promise<void>
  updateSetting: <K extends keyof AppSettings>(key: K, value: AppSettings[K]) => Promise<void>
  getDownloadQuality: () => DownloadQuality
  setDownloadQuality: (quality: DownloadQuality) => Promise<void>
  resetToDefaults: () => Promise<void>
  exportSettings: () => Promise<void>
  importSettings: (file: File) => Promise<void>
}

const defaultSettings: AppSettings = {
  spotifyClientId: '',
  spotifyClientSecret: '',
  mornyeApiUrl: 'http://127.0.0.1:8000/api/v1',
  mornyeAutoStart: true,
  autoStartMornye: true,
  downloadQuality: 'cd',
  downloadDirectory: '',
  downloadEmbedArtwork: true,
  downloadCreatePlaylistFolders: true,
  downloadOrganizeByArtist: true,
  crossfadeDuration: 5.0,
  gaplessPlayback: true,
  normalization: true,
  equalizerEnabled: false,
  equalizerPreset: 'Flat',
  skipSilence: false,
  playbackSpeed: 1.0,
  theme: 'dark',
  language: 'en',
  compactMode: false,
  showLyrics: true,
  showVisualizer: false,
  autoImportSpotify: true,
  syncOnStartup: true,
  monitorDownloads: true,
  logLevel: 'info',
  enableTelemetry: false,
  checkUpdates: true,
}

export const useSettingsStore = create<SettingsStore>()(
  persist(
    (set, get) => ({
      settings: defaultSettings,
      loading: false,

      loadSettings: async () => {
        set({ loading: true })
        try {
          const settings = await invoke<AppSettings>('settings_get')
          set({ settings })
          
          // Apply theme
          document.documentElement.classList.remove('light', 'dark')
          if (settings.theme === 'system') {
            const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
            document.documentElement.classList.add(prefersDark ? 'dark' : 'light')
          } else {
            document.documentElement.classList.add(settings.theme)
          }
        } catch (error) {
          console.error('Failed to load settings:', error)
        } finally {
          set({ loading: false })
        }
      },

      updateSetting: async (key, value) => {
        try {
          await invoke('settings_update', { key, value })
          set({ settings: { ...get().settings, [key]: value } })
          
          // Handle theme changes immediately
          if (key === 'theme') {
            document.documentElement.classList.remove('light', 'dark')
            if (value === 'system') {
              const prefersDark = window.matchMedia('(prefers-color-scheme: dark)').matches
              document.documentElement.classList.add(prefersDark ? 'dark' : 'light')
            } else {
              document.documentElement.classList.add(String(value))
            }
          }
        } catch (error) {
          console.error(`Failed to update setting ${key}:`, error)
        }
      },

      getDownloadQuality: () => {
        return get().settings.downloadQuality
      },

      setDownloadQuality: async (quality) => {
        try {
          await invoke('settings_set_download_quality', { quality })
          set({ settings: { ...get().settings, downloadQuality: quality } })
        } catch (error) {
          console.error('Failed to set download quality:', error)
        }
      },

      resetToDefaults: async () => {
        try {
          await invoke('settings_reset_to_defaults')
          set({ settings: defaultSettings })
        } catch (error) {
          console.error('Failed to reset settings:', error)
        }
      },

      exportSettings: async () => {
        try {
          const settings = get().settings
          const blob = new Blob([JSON.stringify(settings, null, 2)], { type: 'application/json' })
          const url = URL.createObjectURL(blob)
          const a = document.createElement('a')
          a.href = url
          a.download = 'revera-player-settings.json'
          a.click()
          URL.revokeObjectURL(url)
        } catch (error) {
          console.error('Failed to export settings:', error)
        }
      },

      importSettings: async (file) => {
        try {
          const text = await file.text()
          const settings = JSON.parse(text) as Partial<AppSettings>
          const merged = { ...defaultSettings, ...settings }
          
          for (const [key, value] of Object.entries(merged)) {
            await invoke('settings_update', { key, value })
          }
          
          set({ settings: merged })
        } catch (error) {
          console.error('Failed to import settings:', error)
        }
      },
    }),
    {
      name: 'settings-storage',
      partialize: (state) => ({
        // Persist only UI preferences, not sensitive data
        settings: {
          theme: state.settings.theme,
          language: state.settings.language,
          compactMode: state.settings.compactMode,
          showLyrics: state.settings.showLyrics,
          showVisualizer: state.settings.showVisualizer,
          crossfadeDuration: state.settings.crossfadeDuration,
          gaplessPlayback: state.settings.gaplessPlayback,
          normalization: state.settings.normalization,
          equalizerEnabled: state.settings.equalizerEnabled,
          equalizerPreset: state.settings.equalizerPreset,
          skipSilence: state.settings.skipSilence,
          playbackSpeed: state.settings.playbackSpeed,
          autoImportSpotify: state.settings.autoImportSpotify,
          syncOnStartup: state.settings.syncOnStartup,
          monitorDownloads: state.settings.monitorDownloads,
          logLevel: state.settings.logLevel,
          enableTelemetry: state.settings.enableTelemetry,
          checkUpdates: state.settings.checkUpdates,
        },
      }),
    }
  )
)