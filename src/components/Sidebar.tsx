import React, { useState, useEffect } from 'react'
import { NavLink, useLocation } from 'react-router-dom'
import { 
  Home, 
  Search, 
  Library, 
  Heart, 
  PlusCircle, 
  ChevronRight, 
  ChevronDown,
  Settings,
  Music,
  Headphones,
  Clock,
  Download,
  Cloud,
  ExternalLink,
  MoreHorizontal,
  Menu,
  X
} from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { useLibraryStore, Playlist } from '../store/libraryStore'
import { useAuthStore } from '../store/authStore'
import { useSettingsStore } from '../store/settingsStore'

interface SidebarProps {
  collapsed?: boolean
  onToggle?: () => void
}

const SOURCE_ICONS = {
  spotify: '💚',
  ytmusic: '🔴',
  local: '💿',
  mornye: '🎵',
}

const Sidebar: React.FC<SidebarProps> = ({ collapsed = false, onToggle }) => {
  const location = useLocation()
  const [expanded, setExpanded] = useState(!collapsed)
  const [playlists, setPlaylists] = useState<Record<string, Playlist[]>>({})
  const [showAllPlaylists, setShowAllPlaylists] = useState<Record<string, boolean>>({})
  const [mobileOpen, setMobileOpen] = useState(false)
  
  const { playlists: allPlaylists, getPlaylists } = useLibraryStore()
  const { authenticated } = useAuthStore()
  const { settings } = useSettingsStore()

  useEffect(() => {
    // Group playlists by source
    const grouped = allPlaylists.reduce((acc, playlist) => {
      if (!acc[playlist.source]) acc[playlist.source] = []
      acc[playlist.source].push(playlist)
      return acc
    }, {} as Record<string, Playlist[]>)
    setPlaylists(grouped)
  }, [allPlaylists])

  useEffect(() => {
    getPlaylists()
  }, [getPlaylists])

  const sources = [
    { id: 'spotify', label: 'Spotify', icon: '💚', requiresAuth: true },
    { id: 'ytmusic', label: 'YouTube Music', icon: '🔴', requiresAuth: true },
    { id: 'local', label: 'Archivos locales', icon: '💿', requiresAuth: false },
    { id: 'mornye', label: 'Descargas (Mornye)', icon: '🎵', requiresAuth: false },
  ]

  const handleSourceClick = async (sourceId: string) => {
    if (sourceId === 'spotify' && !authenticated) {
      // Trigger Spotify login
      return
    }
    await getPlaylists(sourceId)
  }

  if (collapsed && !mobileOpen) {
    return (
      <aside className="w-16 bg-gray-900/50 border-r border-gray-800 flex flex-col -webkit-app-region:drag" style={{ WebkitAppRegion: 'drag' }}>
        <div className="flex flex-col items-center pt-8 -webkit-app-region:no-drag" style={{ WebkitAppRegion: 'no-drag' }}>
          <NavLink to="/" className={({ isActive }) => `p-2 rounded-lg transition-colors ${isActive ? 'bg-green-500/20 text-green-400' : 'text-gray-400 hover:text-white hover:bg-gray-800'}`} title="Inicio">
            <Home className="w-5 h-5" />
          </NavLink>
          <NavLink to="/search" className={({ isActive }) => `p-2 rounded-lg transition-colors mt-2 ${isActive ? 'bg-green-500/20 text-green-400' : 'text-gray-400 hover:text-white hover:bg-gray-800'}`} title="Buscar">
            <Search className="w-5 h-5" />
          </NavLink>
          <NavLink to="/library" className={({ isActive }) => `p-2 rounded-lg transition-colors mt-2 ${isActive ? 'bg-green-500/20 text-green-400' : 'text-gray-400 hover:text-white hover:bg-gray-800'}`} title="Biblioteca">
            <Library className="w-5 h-5" />
          </NavLink>
        </div>
      </aside>
    )
  }

  return (
    <aside className={`fixed inset-y-0 left-0 z-50 w-64 bg-gray-900/50 border-r border-gray-800 flex flex-col transition-all duration-300 lg:relative lg:translate-x-0 ${mobileOpen ? 'translate-x-0' : '-translate-x-full'}`}>
      {/* Mobile close button */}
      <div className="lg:hidden p-4 flex justify-end -webkit-app-region:no-drag" style={{ WebkitAppRegion: 'no-drag' }}>
        <button onClick={() => setMobileOpen(false)} className="p-2 rounded-lg hover:bg-gray-800 text-gray-400 hover:text-white">
          <X className="w-5 h-5" />
        </button>
      </div>

      <div className="flex-1 overflow-y-auto scrollbar-thin -webkit-app-region:no-drag" style={{ WebkitAppRegion: 'no-drag' }}>
        {/* Main Navigation */}
        <nav className="p-4 space-y-1">
          <NavLink 
            to="/" 
            className={({ isActive }) => `flex items-center gap-3 px-3 py-2 rounded-lg text-gray-300 hover:text-white hover:bg-gray-800 transition-colors ${isActive ? 'bg-green-500/20 text-green-400 font-medium' : ''}`}
          >
            <Home className="w-5 h-5 flex-shrink-0" />
            <span>Inicio</span>
          </NavLink>
          
          <NavLink 
            to="/search" 
            className={({ isActive }) => `flex items-center gap-3 px-3 py-2 rounded-lg text-gray-300 hover:text-white hover:bg-gray-800 transition-colors ${isActive ? 'bg-green-500/20 text-green-400 font-medium' : ''}`}
          >
            <Search className="w-5 h-5 flex-shrink-0" />
            <span>Buscar</span>
          </NavLink>
          
          <NavLink 
            to="/library" 
            className={({ isActive }) => `flex items-center gap-3 px-3 py-2 rounded-lg text-gray-300 hover:text-white hover:bg-gray-800 transition-colors ${isActive ? 'bg-green-500/20 text-green-400 font-medium' : ''}`}
          >
            <Library className="w-5 h-5 flex-shrink-0" />
            <span>Biblioteca</span>
          </NavLink>
        </nav>

        <div className="px-4 pb-4 border-b border-gray-800">
          <h3 className="text-xs font-semibold text-gray-500 uppercase tracking-wider mb-3">Fuentes</h3>
          <div className="space-y-1">
            {sources.map(source => (
              <button
                key={source.id}
                onClick={() => handleSourceClick(source.id)}
                disabled={source.requiresAuth && !authenticated}
                className={`w-full flex items-center gap-3 px-3 py-2 rounded-lg transition-colors ${location.pathname.startsWith(`/${source.id}`) ? 'bg-green-500/20 text-green-400' : 'text-gray-300 hover:text-white hover:bg-gray-800'} ${source.requiresAuth && !authenticated ? 'opacity-50 cursor-not-allowed' : ''}`}
              >
                <span className="text-lg">{source.icon}</span>
                <span className="flex-1 text-left">{source.label}</span>
                {source.requiresAuth && !authenticated && (
                  <ExternalLink className="w-4 h-4 text-gray-500" />
                )}
              </button>
            ))}
          </div>
        </div>

        {/* Playlists by source */}
        <div className="p-4 space-y-4">
          {Object.entries(playlists).map(([sourceId, sourcePlaylists]) => {
            const isExpanded = showAllPlaylists[sourceId] || false
            const displayPlaylists = isExpanded ? sourcePlaylists : sourcePlaylists.slice(0, 5)
            
            return (
              <div key={sourceId}>
                <div className="flex items-center justify-between mb-2">
                  <h3 className="text-xs font-semibold text-gray-500 uppercase tracking-wider flex items-center gap-2">
                    <span>{SOURCE_ICONS[sourceId as keyof typeof SOURCE_ICONS] || '📁'}</span>
                    {sources.find(s => s.id === sourceId)?.label || sourceId}
                  </h3>
                  {sourcePlaylists.length > 5 && (
                    <button
                      onClick={() => setShowAllPlaylists(prev => ({ ...prev, [sourceId]: !prev[sourceId] }))}
                      className="p-1 rounded hover:bg-gray-800 text-gray-500 hover:text-white"
                    >
                      <ChevronDown className={`w-4 h-4 transition-transform ${isExpanded ? 'rotate-180' : ''}`} />
                    </button>
                  )}
                </div>
                
                <div className="space-y-1">
                  {displayPlaylists.map(playlist => (
                    <NavLink
                      key={playlist.id}
                      to={`/playlist/${playlist.id}`}
                      className={({ isActive }) => `flex items-center gap-3 px-3 py-2 rounded-lg text-gray-300 hover:text-white hover:bg-gray-800 transition-colors truncate ${isActive ? 'bg-green-500/20 text-green-400 font-medium' : ''}`}
                    >
                      {playlist.coverUrl ? (
                        <img src={playlist.coverUrl} alt="" className="w-8 h-8 rounded object-cover flex-shrink-0" />
                      ) : (
                        <div className="w-8 h-8 rounded bg-gray-700 flex items-center justify-center flex-shrink-0">
                          <Music className="w-4 h-4 text-gray-500" />
                        </div>
                      )}
                      <span className="flex-1 truncate">{playlist.name}</span>
                      <span className="text-xs text-gray-500">{playlist.trackCount} canciones</span>
                    </NavLink>
                  ))}
                </div>
              </div>
            )
          })}
          
          {Object.keys(playlists).length === 0 && (
            <div className="text-center py-8 text-gray-500">
              <p className="text-sm">No hay playlists</p>
              <p className="text-xs mt-1">Conecta Spotify o importa archivos</p>
            </div>
          )}
        </div>

        {/* Create playlist */}
        <div className="px-4 pb-4">
          <button className="w-full flex items-center gap-3 px-3 py-2 rounded-lg text-gray-300 hover:text-white hover:bg-gray-800 transition-colors">
            <PlusCircle className="w-5 h-5 flex-shrink-0" />
            <span>Crear playlist</span>
          </button>
        </div>
      </div>

      {/* Bottom section */}
      <div className="p-4 border-t border-gray-800 -webkit-app-region:no-drag" style={{ WebkitAppRegion: 'no-drag' }}>
        <NavLink 
          to="/settings" 
          className={({ isActive }) => `flex items-center gap-3 px-3 py-2 rounded-lg text-gray-300 hover:text-white hover:bg-gray-800 transition-colors ${isActive ? 'bg-green-500/20 text-green-400' : ''}`}
        >
          <Settings className="w-5 h-5 flex-shrink-0" />
          <span>Ajustes</span>
        </NavLink>
      </div>
    </aside>
  )
}

export default Sidebar