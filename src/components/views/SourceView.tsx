import React, { useEffect, useState } from 'react'
import { useParams, useNavigate } from 'react-router-dom'
import { invoke } from '@tauri-apps/api/core'
import { Search, ChevronLeft, Music, ListMusic, User, Album, Grid, List, Filter, Loader2, ExternalLink, Play } from 'lucide-react'
import { usePlaybackStore } from '../../store/playbackStore'

type SourceType = 'spotify' | 'ytmusic'

interface SourceItem {
  id: string
  name: string
  type: 'playlist' | 'album' | 'artist' | 'track'
  coverUrl?: string
  subtitle?: string
  uri?: string
}

export const SourceView: React.FC = () => {
  const { sourceId } = useParams<{ sourceId: SourceType }>()
  const navigate = useNavigate()
  const [items, setItems] = useState<SourceItem[]>([])
  const [loading, setLoading] = useState(true)
  const [viewMode, setViewMode] = useState<'grid' | 'list'>('grid')
  const [searchQuery, setSearchQuery] = useState('')
  const [ytmusicAuth, setYtmusicAuth] = useState<{authenticated: boolean} | null>(null)
  const { play } = usePlaybackStore()

  const sourceInfo = {
    spotify: { name: 'Spotify', icon: '💚', color: 'text-green-400' },
    ytmusic: { name: 'YouTube Music', icon: '🔴', color: 'text-red-400' },
  }

  const currentSource = sourceInfo[sourceId === 'ytmusic' ? 'ytmusic' : 'spotify']

  useEffect(() => {
    checkYTMusicAuth()
    loadSourceData()
  }, [sourceId])

  const checkYTMusicAuth = async () => {
    try {
      const status = await invoke<{authenticated: boolean}>('ytmusic_get_auth_status')
      setYtmusicAuth(status)
    } catch (error) {
      setYtmusicAuth({authenticated: false})
    }
  }

  const handleYTMusicLogin = async () => {
    try {
      await invoke('ytmusic_login');
      const status = await invoke<{authenticated: boolean}>('ytmusic_get_auth_status');
      setYtmusicAuth(status);
      loadSourceData()
    } catch (error) {
      console.error('YTMusic login failed:', error)
    }
  }

  const loadSourceData = async () => {
    if (!sourceId) return
    
    // Check auth for YTMusic
    if (sourceId === 'ytmusic' && !ytmusicAuth?.authenticated) {
      setLoading(false)
      return
    }
    
    setLoading(true)
    try {
      if (sourceId === 'ytmusic') {
        // Search YTMusic for playlists
        const results = await invoke<any>('ytmusic_search', { 
          query: 'playlist', 
          filter: 'playlists',
          limit: 20 
        })
        // Transform results
        setItems(transformYTMusicResults(results))
      } else {
        // Mock Spotify data for now
        setItems([
          { id: '1', name: 'Today\'s Top Hits', type: 'playlist', subtitle: '50 canciones', uri: 'spotify:playlist:37i9dQZF1DXcBWIGo4BM5M' },
          { id: '2', name: 'RapCaviar', type: 'playlist', subtitle: '80 canciones', uri: 'spotify:playlist:37i9dQZF1DX0XUsuxWHRQd' },
          { id: '3', name: 'Viva Latino', type: 'playlist', subtitle: '100 canciones', uri: 'spotify:playlist:37i9dQZF1DX10zKzsJ2jva' },
        ])
      }
    } catch (error) {
      console.error('Failed to load source:', error)
    } finally {
      setLoading(false)
    }
  }

  const transformYTMusicResults = (data: any): SourceItem[] => {
    // Transform YTMusic search results to SourceItem
    // This is a simplified transform
    return []
  }

  const handleSearch = async (query: string) => {
    if (!query.trim()) {
      loadSourceData()
      return
    }
    setLoading(true)
    try {
      if (sourceId === 'ytmusic') {
        const results = await invoke<any>('ytmusic_search', { 
          query, 
          filter: 'playlists',
          limit: 20 
        })
        setItems(transformYTMusicResults(results))
      }
    } catch (error) {
      console.error('Search failed:', error)
    } finally {
      setLoading(false)
    }
  }

  const handlePlay = (uri: string) => {
    play(undefined, uri)
  }

  // Show login prompt for YTMusic if not authenticated
  if (sourceId === 'ytmusic' && !ytmusicAuth?.authenticated) {
    return (
      <div className="flex-1 flex flex-col overflow-hidden">
        <div className="p-6 border-b border-gray-800">
          <div className="max-w-7xl mx-auto">
            <div className="flex items-center gap-4 mb-4">
              <button onClick={() => navigate('/settings')} className="p-2 rounded-lg hover:bg-gray-800 text-gray-400 hover:text-white">
                <ChevronLeft className="w-5 h-5" />
              </button>
              <div>
                <span className="text-2xl">{currentSource.icon}</span>
                <h1 className="text-3xl font-bold text-white ml-2">{currentSource.name}</h1>
              </div>
            </div>
          </div>
        </div>
        <div className="flex-1 flex items-center justify-center p-6">
          <div className="text-center max-w-md">
            <div className="w-24 h-24 mx-auto mb-6 rounded-full bg-red-500/20 flex items-center justify-center">
              <Music className="w-12 h-12 text-red-500" />
            </div>
            <h2 className="text-2xl font-bold text-white mb-3">Inicia sesión en YouTube Music</h2>
            <p className="text-gray-400 mb-6">
              Para explorar el catálogo de YouTube Music, necesitas iniciar sesión.
              Se abrirá una ventana segura de Google para autenticarte.
            </p>
            <button 
              onClick={handleYTMusicLogin}
              className="btn-primary px-8 py-3 text-lg"
            >
              <Music className="w-5 h-5 mr-2" />
              Iniciar sesión en YouTube Music
            </button>
            <p className="text-xs text-gray-500 mt-4">
              Tus credenciales nunca salen de esta ventana. Usamos el flujo oficial de Google OAuth.
            </p>
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="flex-1 flex flex-col overflow-hidden">
      {/* Source Header */}
      <div className="p-6 border-b border-gray-800">
        <div className="max-w-7xl mx-auto">
          <div className="flex items-center gap-4 mb-4">
            <button onClick={() => navigate('/settings')} className="p-2 rounded-lg hover:bg-gray-800 text-gray-400 hover:text-white">
              <ChevronLeft className="w-5 h-5" />
            </button>
            <div>
              <span className="text-2xl">{currentSource.icon}</span>
              <h1 className="text-3xl font-bold text-white ml-2">{currentSource.name}</h1>
            </div>
          </div>
          
          <div className="relative max-w-xl">
            <Search className="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-500" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e: React.ChangeEvent<HTMLInputElement>) => setSearchQuery(e.target.value)}
              onKeyDown={(e: React.KeyboardEvent<HTMLInputElement>) => e.key === 'Enter' && handleSearch((e.target as HTMLInputElement).value)}
              placeholder={`Buscar en ${currentSource.name}...`}
              className="w-full px-12 py-3 pl-12 bg-gray-800/50 border border-gray-700 rounded-full text-white placeholder-gray-500 focus:outline-none focus:border-green-500 focus:bg-gray-800"
            />
          </div>
        </div>
      </div>

      {/* Content */}
      <div className="flex-1 overflow-y-auto p-6 scrollbar-thin">
        <div className="max-w-7xl mx-auto">
          <div className="flex items-center justify-between mb-6">
            <h2 className="text-xl font-semibold text-white">Explorar</h2>
            <div className="flex items-center gap-2">
              <button
                onClick={() => setViewMode('grid')}
                className={`p-2 rounded ${viewMode === 'grid' ? 'bg-green-500/20 text-green-400' : 'text-gray-400 hover:text-white hover:bg-gray-800'}`}
              >
                <Grid className="w-5 h-5" />
              </button>
              <button
                onClick={() => setViewMode('list')}
                className={`p-2 rounded ${viewMode === 'list' ? 'bg-green-500/20 text-green-400' : 'text-gray-400 hover:text-white hover:bg-gray-800'}`}
              >
                <List className="w-5 h-5" />
              </button>
            </div>
          </div>

          {loading && (
            <div className="flex items-center justify-center py-12">
              <Loader2 className="w-8 h-8 animate-spin text-green-500" />
            </div>
          )}

          {!loading && items.length === 0 && (
            <div className="text-center py-16">
              <div className="w-24 h-24 mx-auto mb-6 rounded-full bg-gray-800 flex items-center justify-center">
                <Music className="w-12 h-12 text-gray-600" />
              </div>
              <h2 className="text-xl font-semibold text-white mb-2">No hay contenido</h2>
              <p className="text-gray-400">Intenta buscar o verifica tu conexión</p>
            </div>
          )}

          {!loading && items.length > 0 && (
            viewMode === 'grid' ? (
              <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
                {items.map(item => (
                  <div key={item.id} className="group" onClick={() => handlePlay(item.uri || '')}>
                    <div className="relative aspect-square rounded-lg overflow-hidden bg-gray-800 group-hover:scale-105 transition-transform duration-200 cursor-pointer">
                      {item.coverUrl ? (
                        <img src={item.coverUrl} alt={item.name} className="w-full h-full object-cover" />
                      ) : (
                        <div className="w-full h-full bg-gradient-to-br from-gray-700 to-gray-900 flex items-center justify-center">
                          {item.type === 'album' ? <Album className="w-12 h-12 text-gray-600" /> : 
                           item.type === 'artist' ? <User className="w-12 h-12 text-gray-600" /> :
                           <ListMusic className="w-12 h-12 text-gray-600" />}
                        </div>
                      )}
                      <div className="absolute inset-0 bg-black/40 opacity-0 group-hover:opacity-100 transition-opacity flex items-center justify-center">
                        <button className="w-12 h-12 rounded-full bg-green-500 flex items-center justify-center text-black hover:bg-green-400 transform group-hover:scale-110 transition-transform">
                          <Play className="w-6 h-6" />
                        </button>
                      </div>
                    </div>
                    <h3 className="text-sm font-medium text-white mt-2 truncate">{item.name}</h3>
                    <p className="text-xs text-gray-400 truncate">{item.subtitle}</p>
                  </div>
                ))}
              </div>
            ) : (
              <div className="overflow-x-auto">
                <table className="w-full text-left">
                  <thead>
                    <tr className="border-b border-gray-800">
                      <th className="pb-3 font-medium text-gray-400 w-12 text-center">#</th>
                      <th className="pb-3 font-medium text-gray-400">TÍTULO</th>
                      <th className="pb-3 font-medium text-gray-400">TIPO</th>
                      <th className="pb-3 font-medium text-gray-400">DETALLES</th>
                    </tr>
                  </thead>
                  <tbody>
                    {items.map((item, index) => (
                      <tr key={item.id} className="border-b border-gray-800/50 hover:bg-gray-800/50 cursor-pointer" onClick={() => handlePlay(item.uri || '')}>
                        <td className="py-3 text-gray-400 text-center">{index + 1}</td>
                        <td className="py-3">
                          <div className="flex items-center gap-3">
                            {item.coverUrl && <img src={item.coverUrl} alt="" className="w-10 h-10 rounded object-cover" />}
                            <span className="font-medium text-white truncate max-w-xs">{item.name}</span>
                          </div>
                        </td>
                        <td className="py-3">
                          <span className={`px-2 py-0.5 rounded text-xs ${
                            item.type === 'playlist' ? 'bg-purple-500/20 text-purple-400' :
                            item.type === 'album' ? 'bg-blue-500/20 text-blue-400' :
                            item.type === 'artist' ? 'bg-orange-500/20 text-orange-400' :
                            'bg-green-500/20 text-green-400'
                          }`}>
                            {item.type}
                          </span>
                        </td>
                        <td className="py-3 text-gray-400 truncate max-w-xs">{item.subtitle}</td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              </div>
            )
          )}
        </div>
      </div>
    </div>
  )
}

export default SourceView