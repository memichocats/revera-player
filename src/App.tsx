import React, { useEffect, useState } from 'react'
import { BrowserRouter } from 'react-router-dom'
import { invoke } from '@tauri-apps/api/core'
import { listen, UnlistenFn } from '@tauri-apps/api/event'
import Sidebar from './components/Sidebar'
import { MainView } from './components/MainView'
import { PlayerBar } from './components/PlayerBar'
import { TitleBar } from './components/TitleBar'
import { useAuthStore } from './store/authStore'
import { usePlaybackStore } from './store/playbackStore'
import { useLibraryStore } from './store/libraryStore'
import { useSettingsStore } from './store/settingsStore'
import './App.css'

function App() {
  const [initialized, setInitialized] = useState(false)
  const [windowMaximized, setWindowMaximized] = useState(false)
  
  const { checkAuth, authenticated } = useAuthStore()
  const { initializePlayback } = usePlaybackStore()
  const { loadLibrary } = useLibraryStore()
  const { loadSettings } = useSettingsStore()

  useEffect(() => {
    const init = async () => {
      try {
        // Load settings first
        await loadSettings()
        
        // Check authentication
        await checkAuth()
        
        // Initialize playback
        await initializePlayback()
        
        // Load library
        await loadLibrary()
        
        setInitialized(true)
      } catch (error) {
        console.error('Failed to initialize app:', error)
        setInitialized(true)
      }
    }
    
    init()
    
    // Listen for window state changes
    const unlistenMaximize = listen('tauri://resize', () => {
      // Could track maximize state here
    })
    
    return () => {
      unlistenMaximize.then(fn => fn())
    }
  }, [checkAuth, loadSettings, initializePlayback, loadLibrary])

  if (!initialized) {
    return (
      <div className="fixed inset-0 flex items-center justify-center bg-black">
        <div className="flex flex-col items-center gap-4">
          <div className="w-16 h-16 rounded-full bg-green-500/20 flex items-center justify-center">
            <svg className="w-8 h-8 text-green-500" fill="currentColor" viewBox="0 0 24 24">
              <path d="M12 3v10.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z"/>
            </svg>
          </div>
          <div className="spinner"></div>
          <p className="text-gray-400">Iniciando Revera Player...</p>
        </div>
      </div>
    )
  }

  return (
    // Sidebar (NavLink/useLocation) and MainView (Routes/useParams) need a Router.
    <BrowserRouter>
      <div className="flex h-screen w-screen bg-black overflow-hidden">
        {/* Title Bar (Windows custom title bar) */}
        <TitleBar onMaximizeChange={setWindowMaximized} />

        {/* Main App Layout */}
        <div className="flex-1 flex flex-col overflow-hidden">
          {/* Sidebar + Main Content */}
          <div className="flex-1 flex overflow-hidden">
            <Sidebar />

            {/* Vertical divider */}
            <div className="w-px bg-gray-800 hidden lg:block" />

            {/* Main View */}
            <MainView />
          </div>

          {/* Player Bar */}
          <PlayerBar />
        </div>
      </div>
    </BrowserRouter>
  )
}

export default App