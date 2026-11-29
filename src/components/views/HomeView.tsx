import React, { useEffect, useState } from 'react'
import { Link } from 'react-router-dom'
import { invoke } from '@tauri-apps/api/core'
import { Play, Shuffle, Heart, Plus, Clock, Music, Headphones, MoreHorizontal, ChevronRight } from 'lucide-react'
import { useLibraryStore } from '../../store/libraryStore'
import { usePlaybackStore } from '../../store/playbackStore'

interface RecentItem {
  id: string
  name: string
  type: 'playlist' | 'album' | 'artist' | 'track'
  coverUrl?: string
  subtitle?: string
  uri?: string
}

export const HomeView: React.FC = () => {
  const [recentItems, setRecentItems] = useState<RecentItem[]>([])
  const [madeForYou, setMadeForYou] = useState<RecentItem[]>([])
  const [loading, setLoading] = useState(true)
  const { playlists, getPlaylists, getRecentlyPlayed } = useLibraryStore()
  const { play } = usePlaybackStore()

  useEffect(() => {
    loadHomeData()
  }, [])

  const loadHomeData = async () => {
    setLoading(true)
    try {
      await getPlaylists()
      await getRecentlyPlayed(20)
      
      // Transform playlists for home view
      const recent = playlists.slice(0, 6).map(p => ({
        id: p.id,
        name: p.name,
        type: 'playlist' as const,
        coverUrl: p.coverUrl,
        subtitle: `${p.trackCount} canciones • ${p.source}`,
        uri: `playlist:${p.id}`,
      }))
      setRecentItems(recent)

      // Mock made for you
      setMadeForYou([
        { id: 'daily-mix-1', name: 'Daily Mix 1', type: 'playlist', subtitle: 'Basado en tu historial', uri: 'spotify:playlist:daily-mix-1' },
        { id: 'discover-weekly', name: 'Descubrimiento semanal', type: 'playlist', subtitle: 'Actualizado cada lunes', uri: 'spotify:playlist:discover-weekly' },
        { id: 'release-radar', name: 'Radar de novedades', type: 'playlist', subtitle: 'Nuevos lanzamientos', uri: 'spotify:playlist:release-radar' },
      ])
    } catch (error) {
      console.error('Failed to load home:', error)
    } finally {
      setLoading(false)
    }
  }

  const handlePlay = (uri: string) => {
    play(undefined, uri)
  }

  const handleShufflePlay = (uri: string) => {
    // Would need shuffle parameter
    play(undefined, uri)
  }

  if (loading) {
    return (
      <div className="flex-1 flex items-center justify-center">
        <div className="spinner"></div>
      </div>
    )
  }

  return (
    <div className="flex-1 overflow-y-auto p-6 scrollbar-thin">
      <div className="max-w-7xl mx-auto space-y-8">
        {/* Welcome Section */}
        <section>
          <h1 className="text-3xl font-bold text-white mb-6">Buenas tardes</h1>
          
          {/* Recently Played */}
          {recentItems.length > 0 && (
            <section className="mb-8">
              <div className="flex items-center justify-between mb-4">
                <h2 className="text-xl font-semibold text-white">Vuelve a escuchar</h2>
                <Link to="/library" className="text-sm text-gray-400 hover:text-white">Ver todo</Link>
              </div>
              <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-4">
                {recentItems.map(item => (
                  <Link key={item.id} to={`/playlist/${item.id}`} className="group">
                    <div className="relative aspect-square rounded-lg overflow-hidden bg-gray-800 group-hover:scale-105 transition-transform duration-200">
                      {item.coverUrl ? (
                        <img src={item.coverUrl} alt={item.name} className="w-full h-full object-cover" />
                      ) : (
                        <div className="w-full h-full flex items-center justify-center">
                          <Music className="w-12 h-12 text-gray-600" />
                        </div>
                      )}
                      <div className="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                        <button 
                          onClick={(e) => { e.preventDefault(); handlePlay(item.uri || '') }}
                          className="w-12 h-12 rounded-full bg-green-500 flex items-center justify-center text-black hover:bg-green-400 transform group-hover:scale-110 transition-transform"
                        >
                          <Play className="w-6 h-6 ml-1" />
                        </button>
                      </div>
                    </div>
                    <h3 className="text-sm font-medium text-white mt-2 truncate">{item.name}</h3>
                    <p className="text-xs text-gray-400 truncate">{item.subtitle}</p>
                  </Link>
                ))}
              </div>
            </section>
          )}

          {/* Made for You */}
          <section className="mb-8">
            <div className="flex items-center justify-between mb-4">
              <h2 className="text-xl font-semibold text-white">Hecho para ti</h2>
              <Link to="/search" className="text-sm text-gray-400 hover:text-white">Ver todo</Link>
            </div>
            <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 gap-4">
              {madeForYou.map(item => (
                <Link key={item.id} to={`/playlist/${item.id}`} className="group">
                  <div className="relative aspect-square rounded-lg overflow-hidden bg-gray-800 group-hover:scale-105 transition-transform duration-200">
                    <div className="w-full h-full bg-gradient-to-br from-green-500/30 to-purple-500/30 flex items-center justify-center">
                      <Music className="w-12 h-12 text-green-400" />
                    </div>
                    <div className="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                      <button 
                        onClick={(e) => { e.preventDefault(); handleShufflePlay(item.uri || '') }}
                        className="w-12 h-12 rounded-full bg-green-500 flex items-center justify-center text-black hover:bg-green-400 transform group-hover:scale-110 transition-transform"
                      >
                        <Shuffle className="w-6 h-6" />
                      </button>
                    </div>
                  </div>
                  <h3 className="text-sm font-medium text-white mt-2 truncate">{item.name}</h3>
                  <p className="text-xs text-gray-400 truncate">{item.subtitle}</p>
                </Link>
              ))}
            </div>
          </section>

          {/* Your Playlists */}
          {playlists.length > 0 && (
            <section>
              <div className="flex items-center justify-between mb-4">
                <h2 className="text-xl font-semibold text-white">Tus playlists</h2>
                <Link to="/library" className="text-sm text-gray-400 hover:text-white">Ver todo</Link>
              </div>
              <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-5 xl:grid-cols-6 gap-4">
                {playlists.slice(0, 12).map(playlist => (
                  <Link key={playlist.id} to={`/playlist/${playlist.id}`} className="group">
                    <div className="relative aspect-square rounded-lg overflow-hidden bg-gray-800 group-hover:scale-105 transition-transform duration-200">
                      {playlist.coverUrl ? (
                        <img src={playlist.coverUrl} alt={playlist.name} className="w-full h-full object-cover" />
                      ) : (
                        <div className="w-full h-full bg-gradient-to-br from-gray-700 to-gray-900 flex items-center justify-center">
                          <Music className="w-12 h-12 text-gray-600" />
                        </div>
                      )}
                      <div className="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                        <button 
                          onClick={(e) => { e.preventDefault(); handlePlay(`playlist:${playlist.id}`) }}
                          className="w-12 h-12 rounded-full bg-green-500 flex items-center justify-center text-black hover:bg-green-400 transform group-hover:scale-110 transition-transform"
                        >
                          <Play className="w-6 h-6 ml-1" />
                        </button>
                      </div>
                    </div>
                    <h3 className="text-sm font-medium text-white mt-2 truncate">{playlist.name}</h3>
                    <p className="text-xs text-gray-400 truncate">{playlist.trackCount} canciones</p>
                  </Link>
                ))}
              </div>
            </section>
          )}

          {/* Empty State */}
          {playlists.length === 0 && recentItems.length === 0 && (
            <div className="text-center py-16">
              <div className="w-24 h-24 mx-auto mb-6 rounded-full bg-gray-800 flex items-center justify-center">
                <Music className="w-12 h-12 text-gray-600" />
              </div>
              <h2 className="text-xl font-semibold text-white mb-2">Bienvenido a Revera Player</h2>
              <p className="text-gray-400 mb-6 max-w-md mx-auto">
                Conecta tu cuenta de Spotify, importa archivos locales o explora YouTube Music para empezar a escuchar.
              </p>
              <div className="flex items-center justify-center gap-4">
                <button className="btn-primary">
                  <Plus className="w-4 h-4 mr-2" />
                  Conectar Spotify
                </button>
                <button className="btn-secondary">
                  <Headphones className="w-4 h-4 mr-2" />
                  Explorar YouTube Music
                </button>
              </div>
            </div>
          )}
        </section>
      </div>
    </div>
  )
}