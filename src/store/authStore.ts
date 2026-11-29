import { create } from 'zustand'
import { persist } from 'zustand/middleware'
import { invoke } from '@tauri-apps/api/core'

// Shape returned by the Rust backend.
// The Rust structs have no serde(rename_all), so serde emits snake_case.
interface SpotifyAuthResponse {
  authenticated: boolean
  user_id: string | null
  display_name: string | null
  email: string | null
  product: string | null
  expires_at: string | null
  scopes: string[]
}

// Store state exposed to components.
interface AuthState {
  authenticated: boolean
  userId: string | null
  displayName: string | null
  email: string | null
  product: string | null
  expiresAt: string | null
  scopes: string[]
}

interface AuthStore extends AuthState {
  checkAuth: () => Promise<void>
  login: () => Promise<void>
  logout: () => Promise<void>
  refreshToken: () => Promise<void>
  getAccessToken: () => Promise<string>
  isPremium: () => Promise<boolean>
}

export const useAuthStore = create<AuthStore>()(
  persist(
    (set, get) => ({
      authenticated: false,
      userId: null,
      displayName: null,
      email: null,
      product: null,
      expiresAt: null,
      scopes: [],

      checkAuth: async () => {
        try {
          const status = await invoke<SpotifyAuthResponse>('spotify_get_auth_status')
          set({
            authenticated: status.authenticated,
            userId: status.user_id,
            displayName: status.display_name,
            email: status.email,
            product: status.product,
            expiresAt: status.expires_at,
            scopes: status.scopes,
          })
        } catch (error) {
          console.error('Failed to check auth status:', error)
          set({ authenticated: false })
        }
      },

      login: async () => {
        try {
          const result = await invoke<{ auth_url: string }>('spotify_login')
          // The auth window will be opened by the backend
          // We just wait for the callback
        } catch (error) {
          console.error('Failed to start login:', error)
          throw error
        }
      },

      logout: async () => {
        try {
          await invoke('spotify_logout')
          set({
            authenticated: false,
            userId: null,
            displayName: null,
            email: null,
            product: null,
            expiresAt: null,
            scopes: [],
          })
        } catch (error) {
          console.error('Failed to logout:', error)
        }
      },

      refreshToken: async () => {
        try {
          await invoke('spotify_refresh_token')
          await get().checkAuth()
        } catch (error) {
          console.error('Failed to refresh token:', error)
          throw error
        }
      },

      getAccessToken: async () => {
        // This would need a specific command to get the token
        // For now, return empty - the backend handles token management
        return ''
      },

      isPremium: async () => {
        const state = get()
        return state.product === 'premium'
      },
    }),
    {
      name: 'auth-storage',
      partialize: (state) => ({
        // Don't persist sensitive auth state, only UI preferences
      }),
    }
  )
)