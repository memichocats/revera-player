import React, { useState, useEffect } from 'react'
import { Link } from 'react-router-dom'
import { Plus, Heart, Download, ListMusic, ChevronRight, MoreHorizontal, Filter, Grid, List } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { useLibraryStore, Playlist, Track } from '../../store/libraryStore'
import { usePlaybackStore } from '../../store/playbackStore'

type ViewMode = 'grid' | 'list'
type LibraryTab = 'playlists' | 'artists' | 'albums' | 'tracks' | 'downloads' | 'liked'

export const LibraryView: React.FC = () => {
  const [activeTab, setActiveTab] = useState<LibraryTab>('playlists')
  const [viewMode, setViewMode] = useState<ViewMode>('grid')
  const [showCreatePlaylist, setShowCreatePlaylist] = useState(false)
  const [newPlaylistName, setNewPlaylistName] = useState('')
  
  const { playlists, folders, getPlaylists, getDownloadedTracks, createPlaylist, getFolders } = useLibraryStore()
  const { play } = usePlaybackStore()

  useEffect(() => {
    getFolders()
  }, [getFolders])

  const handleCreatePlaylist = async () => {
    if (!newPlaylistName.trim()) return
    try {
      await createPlaylist(newPlaylistName.trim())
      setNewPlaylistName('')
      setShowCreatePlaylist(false)
    } catch (error) {
      console.error('Failed to create playlist:', error)
    }
  }

  const handlePlayPlaylist = (playlist: Playlist) => {
    play(undefined, `playlist:${playlist.id}`)
  }

  const handleShufflePlaylist = (playlist: Playlist) => {
    // Would need shuffle parameter
    play(undefined, `playlist:${playlist.id}`)
  }

  const filteredPlaylists = playlists.filter(p => {
    if (activeTab === 'downloads') return p.source === 'mornye'
    if (activeTab === 'liked') return p.sourceId === 'liked' || p.name.toLowerCase().includes('liked')
    // 'downloads' y 'liked' ya se resolvieron arriba; el resto muestra todo.
    return true
  })

  const tabs: { id: LibraryTab; label: string; icon: React.ReactNode; count?: number }[] = [
    { id: 'playlists', label: 'Playlists', icon: <ListMusic className="w-5 h-5" />, count: playlists.length },
    { id: 'liked', label: 'Me gusta', icon: <Heart className="w-5 h-5" /> },
    { id: 'downloads', label: 'Descargas', icon: <Download className="w-5 h-5" />, count: playlists.filter(p => p.source === 'mornye').length },
    { id: 'artists', label: 'Artistas', icon: <Filter className="w-5 h-5" /> },
    { id: 'albums', label: 'Álbumes', icon: <Filter className="w-5 h-5" /> },
  ]

  return (
    <div className="flex-1 flex flex-col overflow-hidden">
      {/* Library Header */}
      <div className="p-6 border-b border-gray-800 flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-white">Biblioteca</h1>
          <p className="text-gray-400 text-sm">Tus playlists, artistas y álbumes guardados</p>
        </div>
        <button 
          onClick={() => setShowCreatePlaylist(true)}
          className="btn-primary"
        >
          <Plus className="w-4 h-4 mr-2" />
          Crear playlist
        </button>
      </div>

      {/* Tabs */}
      <div className="border-b border-gray-800 px-6">
        <nav className="flex gap-1 overflow-x-auto scrollbar-thin pb-2" role="tablist">
          {tabs.map(tab => (
            <button
              key={tab.id}
              onClick={() => setActiveTab(tab.id)}
              role="tab"
              aria-selected={activeTab === tab.id}
              className={`flex items-center gap-2 px-4 py-3 rounded-t-lg text-sm font-medium transition-colors whitespace-nowrap ${
                activeTab === tab.id
                  ? 'text-green-400 border-b-2 border-green-500'
                  : 'text-gray-400 hover:text-white hover:bg-gray-800/50'
              }`}
            >
              {tab.icon}
              {tab.label}
              {tab.count !== undefined && (
                <span className={`px-2 py-0.5 rounded-full text-xs ${
                  activeTab === tab.id ? 'bg-green-500 text-black' : 'bg-gray-700 text-gray-300'
                }`}>
                  {tab.count}
                </span>
              )}
            </button>
          ))}
        </nav>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-6 scrollbar-thin">
        <div className="max-w-7xl mx-auto">
          {activeTab === 'playlists' || activeTab === 'downloads' || activeTab === 'liked' ? (
            <>
              {/* View Mode Toggle */}
              <div className="flex items-center justify-between mb-6">
                <div className="flex items-center gap-2">
                  <button
                    onClick={() => setViewMode('grid')}
                    className={`p-2 rounded ${viewMode === 'grid' ? 'bg-green-500/20 text-green-400' : 'text-gray-400 hover:text-white hover:bg-gray-800'}`}
                    aria-label="Vista en cuadrícula"
                  >
                    <Grid className="w-5 h-5" />
                  </button>
                  <button
                    onClick={() => setViewMode('list')}
                    className={`p-2 rounded ${viewMode === 'list' ? 'bg-green-500/20 text-green-400' : 'text-gray-400 hover:text-white hover:bg-gray-800'}`}
                    aria-label="Vista en lista"
                  >
                    <List className="w-5 h-5" />
                  </button>
                </div>
              </div>

              {viewMode === 'grid' ? (
                (() => {
                  // Group by folder, folders first, loose playlists last.
                  const renderCard = (playlist: Playlist) => (
                    <Link key={playlist.id} to={`/playlist/${playlist.id}`} className="group">
                      <div className="relative aspect-square rounded-lg overflow-hidden bg-gray-800 group-hover:scale-105 transition-transform duration-200">
                        {playlist.coverUrl ? (
                          <img src={playlist.coverUrl} alt={playlist.name} className="w-full h-full object-cover" />
                        ) : (
                          <div className="w-full h-full bg-gradient-to-br from-gray-700 to-gray-900 flex items-center justify-center">
                            <ListMusic className="w-12 h-12 text-gray-600" />
                          </div>
                        )}
                        <div className="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                          <button
                            onClick={(e) => { e.preventDefault(); e.stopPropagation(); handlePlayPlaylist(playlist) }}
                            className="w-12 h-12 rounded-full bg-green-500 flex items-center justify-center text-black hover:bg-green-400 transform group-hover:scale-110 transition-transform"
                          >
                            <Play className="w-6 h-6 ml-1" />
                          </button>
                        </div>
                        {playlist.source === 'mornye' && (
                          <div className="absolute bottom-2 right-2">
                            <span className="px-1.5 py-0.5 bg-green-500/90 text-black text-xs rounded">FLAC</span>
                          </div>
                        )}
                      </div>
                      <h3 className="text-sm font-medium text-white mt-2 truncate">{playlist.name}</h3>
                      <p className="text-xs text-gray-400 truncate">{playlist.trackCount} canciones</p>
                    </Link>
                  )

                  const renderFolder = (name: string, items: Playlist[]) =>
                    items.length === 0 ? null : (
                      <section key={name} className="mb-8">
                        <h2 className="text-sm font-semibold text-gray-500 uppercase tracking-wider mb-4 flex items-center gap-2">
                          {name === 'Sin carpeta' ? (
                            <ListMusic className="w-4 h-4" />
                          ) : (
                            <ChevronRight className="w-4 h-4" />
                          )}
                          {name}
                          <span className="text-gray-600 font-normal normal-case tracking-normal">
                            {items.length} {items.length === 1 ? 'playlist' : 'playlists'}
                          </span>
                        </h2>
                        <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
                          {items.map(renderCard)}
                        </div>
                      </section>
                    )

                  const inFolder = (id: string) => filteredPlaylists.filter((p) => p.folderId === id)
                  const loose = filteredPlaylists.filter((p) => !p.folderId)

                  return (
                    <div>
                      {folders.map((f) => renderFolder(f.name, inFolder(f.id)))}
                      {renderFolder('Sin carpeta', loose)}
                    </div>
                  )
                })()
              ) : (
                <div className="overflow-x-auto">
                  <table className="w-full text-left">
                    <thead>
                      <tr className="border-b border-gray-800">
                        <th className="pb-3 font-medium text-gray-400 w-10">#</th>
                        <th className="pb-3 font-medium text-gray-400">TÍTULO</th>
                        <th className="pb-3 font-medium text-gray-400">CANCIONES</th>
                        <th className="pb-3 font-medium text-gray-400">FUENTE</th>
                        <th className="pb-3 font-medium text-gray-400">ACTUALIZADO</th>
                      </tr>
                    </thead>
                    <tbody>
                      {filteredPlaylists.map((playlist, index) => (
                        <tr key={playlist.id} className="border-b border-gray-800/50 hover:bg-gray-800/50 cursor-pointer" onClick={() => handlePlayPlaylist(playlist)}>
                          <td className="py-3 text-gray-400">{index + 1}</td>
                          <td className="py-3">
                            <Link to={`/playlist/${playlist.id}`} className="flex items-center gap-3">
                              {playlist.coverUrl ? (
                                <img src={playlist.coverUrl} alt="" className="w-10 h-10 rounded object-cover" />
                              ) : (
                                <div className="w-10 h-10 rounded bg-gray-700 flex items-center justify-center">
                                  <ListMusic className="w-5 h-5 text-gray-500" />
                                </div>
                              )}
                              <span className="font-medium text-white truncate max-w-xs">{playlist.name}</span>
                            </Link>
                          </td>
                          <td className="py-3 text-gray-300">{playlist.trackCount}</td>
                          <td className="py-3">
                            <span className={`px-2 py-0.5 rounded text-xs ${
                              playlist.source === 'spotify' ? 'bg-green-500/20 text-green-400' :
                              playlist.source === 'ytmusic' ? 'bg-red-500/20 text-red-400' :
                              playlist.source === 'mornye' ? 'bg-blue-500/20 text-blue-400' :
                              'bg-gray-500/20 text-gray-400'
                            }`}>
                              {playlist.source}
                            </span>
                          </td>
                          <td className="py-3 text-gray-400">{playlist.syncedAt ? new Date(playlist.syncedAt).toLocaleDateString() : '-'}</td>
                        </tr>
                      ))}
                    </tbody>
                  </table>
                </div>
              )}

              {filteredPlaylists.length === 0 && (
                <div className="text-center py-16">
                  <div className="w-24 h-24 mx-auto mb-6 rounded-full bg-gray-800 flex items-center justify-center">
                    <ListMusic className="w-12 h-12 text-gray-600" />
                  </div>
                  <h2 className="text-xl font-semibold text-white mb-2">No hay playlists</h2>
                  <p className="text-gray-400 mb-6">Crea tu primera playlist o importa desde Spotify</p>
                  <button onClick={() => setShowCreatePlaylist(true)} className="btn-primary">
                    <Plus className="w-4 h-4 mr-2" />
                    Crear playlist
                  </button>
                </div>
              )}
            </>
          ) : (
            <div className="text-center py-16">
              <div className="w-24 h-24 mx-auto mb-6 rounded-full bg-gray-800 flex items-center justify-center">
                <Filter className="w-12 h-12 text-gray-600" />
              </div>
              <h2 className="text-xl font-semibold text-white mb-2">Próximamente</h2>
              <p className="text-gray-400">Vista de {tabs.find(t => t.id === activeTab)?.label} en desarrollo</p>
            </div>
          )}
        </div>
      </div>

      {/* Create Playlist Modal */}
      {showCreatePlaylist && (
        <div className="fixed inset-0 bg-black/80 backdrop-blur-sm z-50 flex items-center justify-center p-4">
          <div className="bg-gray-900 rounded-xl p-6 w-full max-w-md animate-scale-in">
            <h2 className="text-xl font-bold text-white mb-4">Crear nueva playlist</h2>
            <input
              type="text"
              value={newPlaylistName}
              onChange={(e) => setNewPlaylistName(e.target.value)}
              placeholder="Nombre de la playlist"
              className="w-full px-4 py-3 bg-gray-800 border border-gray-700 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:border-green-500 mb-4"
              autoFocus
            />
            <div className="flex gap-3 justify-end">
              <button onClick={() => setShowCreatePlaylist(false)} className="btn-secondary">Cancelar</button>
              <button onClick={handleCreatePlaylist} className="btn-primary">Crear</button>
            </div>
          </div>
        </div>
      )}
    </div>
  )
}

// Need to import Play icon
import { Play } from 'lucide-react'