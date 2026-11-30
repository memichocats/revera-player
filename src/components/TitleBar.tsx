import React, { useEffect, useRef } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Maximize, Minimize, X, ChevronDown } from 'lucide-react'
import { useSettingsStore } from '../store/settingsStore'

interface TitleBarProps {
  onMaximizeChange: (maximized: boolean) => void
}

/**
 * `getCurrentWindow()` touches the window API's internals, which do not exist
 * outside the Tauri runtime. Calling it during render made React unmount the
 * whole tree (black screen), so resolve it lazily and tolerate its absence.
 */
function safeWindow(): ReturnType<typeof getCurrentWindow> | null {
  try {
    return getCurrentWindow()
  } catch {
    return null
  }
}

export const TitleBar: React.FC<TitleBarProps> = ({ onMaximizeChange }) => {
  const { settings } = useSettingsStore()
  const draggableRef = useRef<HTMLDivElement>(null)
  const appWindow = safeWindow()

  const handleMinimize = async () => {
    await invoke('window_minimize')
  }

  const handleMaximize = async () => {
    await invoke('window_maximize')
    const maximized = (await appWindow?.isMaximized()) ?? false
    onMaximizeChange(maximized)
  }

  const handleClose = async () => {
    await invoke('window_close')
  }

  const handleDrag = async () => {
    await invoke('window_drag')
  }

  useEffect(() => {
    const checkMaximized = async () => {
      const maximized = (await appWindow?.isMaximized()) ?? false
      onMaximizeChange(maximized)
    }
    checkMaximized()
  }, [onMaximizeChange, appWindow])

  return (
    <div
      ref={draggableRef}
      className="fixed top-0 left-0 right-0 h-8 z-50 flex items-center justify-between px-2 bg-black/50 backdrop-blur-xl border-b border-gray-800 -webkit-app-region:drag"
      style={{ WebkitAppRegion: 'drag' }}
    >
      <div className="flex items-center gap-2 -webkit-app-region:no-drag" style={{ WebkitAppRegion: 'no-drag' }}>
        <div className="w-6 h-6 rounded-lg bg-green-500 flex items-center justify-center">
          <svg className="w-4 h-4 text-black" fill="currentColor" viewBox="0 0 24 24">
            <path d="M12 3v10.55c-.59-.34-1.27-.55-2-.55-2.21 0-4 1.79-4 4s1.79 4 4 4 4-1.79 4-4V7h4V3h-6z"/>
          </svg>
        </div>
        <span className="text-sm font-medium text-white">Revera Player</span>
      </div>

      <div className="flex items-center gap-1 -webkit-app-region:no-drag" style={{ WebkitAppRegion: 'no-drag' }}>
        {/* Search placeholder */}
        <div className="relative hidden sm:block">
          <input
            type="text"
            placeholder="Buscar en Spotify, YouTube Music..."
            className="w-64 px-3 py-1.5 pl-9 bg-gray-800/50 border border-gray-700 rounded-full text-sm text-white placeholder-gray-500 focus:outline-none focus:border-green-500 focus:bg-gray-800 transition-all"
          />
          <svg className="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-gray-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
          </svg>
        </div>

        {/* Window controls */}
        <div className="flex items-center gap-1">
          <button
            onClick={handleMinimize}
            className="w-8 h-8 flex items-center justify-center rounded-lg hover:bg-gray-800 transition-colors text-gray-400 hover:text-white"
            aria-label="Minimizar"
          >
            <Minimize className="w-4 h-4" />
          </button>
          <button
            onClick={handleMaximize}
            className="w-8 h-8 flex items-center justify-center rounded-lg hover:bg-gray-800 transition-colors text-gray-400 hover:text-white"
            aria-label="Maximizar"
          >
            <Maximize className="w-4 h-4" />
          </button>
          <button
            onClick={handleClose}
            className="w-8 h-8 flex items-center justify-center rounded-lg hover:bg-red-500/20 hover:text-red-400 transition-colors text-gray-400 hover:text-white"
            aria-label="Cerrar"
          >
            <X className="w-4 h-4" />
          </button>
        </div>
      </div>
    </div>
  )
}