import React, { useState, useEffect, useRef } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Search, Music, Album, User, ListMusic, X, Filter, Loader2, Clock } from 'lucide-react'
import { useLibraryStore } from '../../store/libraryStore'

interface SearchResult {
  id: string
  name: string
  type: 'track' | 'album' | 'artist' | 'playlist'
  artists?: string
  album?: string
  coverUrl?: string
  durationMs?: number
  uri?: string
}

export const SearchView: React.FC = () => {
  const [query, setQuery] = useState('')
  const [results, setResults] = useState<SearchResult[]>([])
  const [loading, setLoading] = useState(false)
  const [activeFilter, setActiveFilter] = useState<'all' | 'tracks' | 'albums' | 'artists' | 'playlists'>('all')
  const [recentSearches, setRecentSearches] = useState<string[]>([])
  const inputRef = useRef<HTMLInputElement>(null)
  const { playlists } = useLibraryStore()

  useEffect(() => {
    const saved = localStorage.getItem('recentSearches')
    if (saved) setRecentSearches(JSON.parse(saved))
  }, [])

  const handleSearch = async (searchQuery: string) => {
    if (!searchQuery.trim()) {
      setResults([])
      return
    }

    setLoading(true)
    try {
      // Search both Spotify (via Mornye) and YouTube Music
      const [spotifyResults, ytmusicResults] = await Promise.allSettled([
        invoke<any>('mornye_search', { query: searchQuery }),
        invoke<any>('ytmusic_search', { query: searchQuery, filter: activeFilter !== 'all' ? activeFilter : undefined }),
      ])

      const combinedResults: SearchResult[] = []

      // Parse Spotify results
      if (spotifyResults.status === 'fulfilled') {
        const data = spotifyResults.value
        ;(data?.tracks ?? []).forEach((t: any) => {
          combinedResults.push({
            id: `spotify-${t.id}`,
            name: t.name ?? 'Sin título',
            type: 'track',
            artists: t.artists ?? '',
            album: t.album,
            durationMs: t.durationMs,
            uri: t.uri,
          })
        })
        ;(data?.albums ?? []).forEach((a: any) => {
          combinedResults.push({ id: `spotify-${a.id}`, name: a.name ?? 'Sin título', type: 'album', artists: a.artists ?? '' })
        })
        ;(data?.artists ?? []).forEach((a: any) => {
          combinedResults.push({ id: `spotify-${a.id}`, name: a.name ?? 'Sin título', type: 'artist' })
        })
        ;(data?.playlists ?? []).forEach((p: any) => {
          combinedResults.push({ id: `spotify-${p.id}`, name: p.name ?? 'Sin título', type: 'playlist' })
        })
      }

      // Parse YouTube Music results, de-duplicating by name+artists
      const seen = new Set(combinedResults.map((r) => `${r.type}:${r.name}:${r.artists ?? ''}`))
      if (ytmusicResults.status === 'fulfilled') {
        const data = ytmusicResults.value
        const push = (item: any, type: SearchResult['type']) => {
          const key = `${type}:${item.name}:${item.artists ?? ''}`
          if (seen.has(key)) return
          seen.add(key)
          combinedResults.push({
            id: `ytmusic-${item.id}`,
            name: item.name ?? 'Sin título',
            type,
            artists: item.artists ?? '',
            album: item.album,
            coverUrl: item.coverUrl,
            durationMs: item.durationMs,
            uri: item.uri,
          })
        }
        ;(data?.tracks ?? []).forEach((t: any) => push(t, 'track'))
        ;(data?.albums ?? []).forEach((a: any) => push(a, 'album'))
        ;(data?.artists ?? []).forEach((a: any) => push(a, 'artist'))
        ;(data?.playlists ?? []).forEach((p: any) => push(p, 'playlist'))
      }

      setResults(combinedResults)

      // Save to recent searches
      const updated = [searchQuery, ...recentSearches.filter(s => s !== searchQuery)].slice(0, 10)
      setRecentSearches(updated)
      localStorage.setItem('recentSearches', JSON.stringify(updated))
    } catch (error) {
      console.error('Search failed:', error)
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    const timeout = setTimeout(() => {
      handleSearch(query)
    }, 300)
    return () => clearTimeout(timeout)
  }, [query, activeFilter])

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter') {
      handleSearch(query)
    }
  }

  const clearSearch = () => {
    setQuery('')
    setResults([])
    inputRef.current?.focus()
  }

  return (
    <div className="flex-1 flex flex-col overflow-hidden">
      {/* Search Header */}
      <div className="p-6 border-b border-gray-800">
        <div className="max-w-3xl mx-auto">
          <div className="relative">
            <Search className="absolute left-4 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-500" />
            <input
              ref={inputRef}
              type="text"
              value={query}
              onChange={(e) => setQuery(e.target.value)}
              onKeyDown={handleKeyDown}
              placeholder="Buscar canciones, artistas, álbumes, playlists..."
              className="w-full px-12 py-4 pl-12 bg-gray-800/50 border border-gray-700 rounded-full text-lg text-white placeholder-gray-500 focus:outline-none focus:border-green-500 focus:bg-gray-800"
              autoFocus
            />
            {query && (
              <button
                onClick={clearSearch}
                className="absolute right-4 top-1/2 -translate-y-1/2 p-1 text-gray-400 hover:text-white"
              >
                <X className="w-5 h-5" />
              </button>
            )}
          </div>

          {/* Filters */}
          <div className="flex items-center gap-2 mt-4 overflow-x-auto scrollbar-thin pb-2">
            {['all', 'tracks', 'albums', 'artists', 'playlists'].map(filter => (
              <button
                key={filter}
                onClick={() => setActiveFilter(filter as any)}
                className={`px-4 py-2 rounded-full text-sm font-medium whitespace-nowrap transition-colors ${
                  activeFilter === filter
                    ? 'bg-green-500 text-black'
                    : 'bg-gray-800 text-gray-300 hover:text-white hover:bg-gray-700'
                }`}
              >
                {filter.charAt(0).toUpperCase() + filter.slice(1)}
              </button>
            ))}
          </div>
        </div>
      </div>

      {/* Results */}
      <div className="flex-1 overflow-y-auto p-6 scrollbar-thin">
        <div className="max-w-5xl mx-auto">
          {loading && (
            <div className="flex items-center justify-center py-12">
              <Loader2 className="w-8 h-8 animate-spin text-green-500" />
            </div>
          )}

          {!loading && query && results.length === 0 && (
            <div className="text-center py-12 text-gray-400">
              <Music className="w-16 h-16 mx-auto mb-4 text-gray-700" />
              <p className="text-lg">No se encontraron resultados para "{query}"</p>
              <p className="text-sm mt-2">Intenta con otros términos de búsqueda</p>
            </div>
          )}

          {!loading && !query && recentSearches.length > 0 && (
            <div className="mb-8">
              <h3 className="text-sm font-semibold text-gray-500 uppercase tracking-wider mb-4 flex items-center gap-2">
                <Clock className="w-4 h-4" />
                Búsquedas recientes
              </h3>
              <div className="flex flex-wrap gap-2">
                {recentSearches.map((search, i) => (
                  <button
                    key={i}
                    onClick={() => setQuery(search)}
                    className="px-4 py-2 bg-gray-800 rounded-full text-sm text-gray-300 hover:text-white hover:bg-gray-700 transition-colors"
                  >
                    {search}
                  </button>
                ))}
              </div>
            </div>
          )}

          {/* Results Sections */}
          {results.length > 0 && (
            <div className="space-y-8">
              {['tracks', 'albums', 'artists', 'playlists'].map(type => {
                const typeResults = results.filter(r => r.type === type)
                if (typeResults.length === 0) return null
                
                return (
                  <section key={type}>
                    <div className="flex items-center justify-between mb-4">
                      <h3 className="text-lg font-semibold text-white capitalize">{type}</h3>
                      <span className="text-sm text-gray-400">{typeResults.length} resultados</span>
                    </div>
                    {type === 'tracks' ? (
                      <TrackResultsTable tracks={typeResults} />
                    ) : (
                      <GridResults items={typeResults} type={type} />
                    )}
                  </section>
                )
              })}
            </div>
          )}
        </div>
      </div>
    </div>
  )
}

const TrackResultsTable: React.FC<{ tracks: SearchResult[] }> = ({ tracks }) => (
  <div className="overflow-x-auto">
    <table className="w-full text-left">
      <thead>
        <tr className="border-b border-gray-800">
          <th className="pb-3 font-medium text-gray-400">#</th>
          <th className="pb-3 font-medium text-gray-400">TÍTULO</th>
          <th className="pb-3 font-medium text-gray-400">ARTISTA</th>
          <th className="pb-3 font-medium text-gray-400">ÁLBUM</th>
          <th className="pb-3 font-medium text-gray-400">DURACIÓN</th>
        </tr>
      </thead>
      <tbody>
        {tracks.map((track, index) => (
          <tr key={track.id} className="border-b border-gray-800/50 hover:bg-gray-800/50 cursor-pointer">
            <td className="py-3 text-gray-400">{index + 1}</td>
            <td className="py-3">
              <div className="flex items-center gap-3">
                {track.coverUrl && <img src={track.coverUrl} alt="" className="w-10 h-10 rounded object-cover" />}
                <span className="font-medium text-white truncate max-w-xs">{track.name}</span>
              </div>
            </td>
            <td className="py-3 text-gray-300 truncate max-w-xs">{track.artists}</td>
            <td className="py-3 text-gray-400 truncate max-w-xs">{track.album}</td>
            <td className="py-3 text-gray-400">{track.durationMs ? formatDuration(track.durationMs) : '-'}</td>
          </tr>
        ))}
      </tbody>
    </table>
  </div>
)

const GridResults: React.FC<{ items: SearchResult[]; type: string }> = ({ items, type }) => (
  <div className="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-4 xl:grid-cols-5 gap-4">
    {items.map(item => (
      <div key={item.id} className="group">
        <div className="relative aspect-square rounded-lg overflow-hidden bg-gray-800 group-hover:scale-105 transition-transform duration-200">
          {item.coverUrl ? (
            <img src={item.coverUrl} alt={item.name} className="w-full h-full object-cover" />
          ) : (
            <div className="w-full h-full flex items-center justify-center bg-gradient-to-br from-gray-700 to-gray-900">
              {type === 'album' ? <Album className="w-12 h-12 text-gray-600" /> : 
               type === 'artist' ? <User className="w-12 h-12 text-gray-600" /> :
               <ListMusic className="w-12 h-12 text-gray-600" />}
            </div>
          )}
        </div>
        <h4 className="text-sm font-medium text-white mt-2 truncate">{item.name}</h4>
        {item.artists && <p className="text-xs text-gray-400 truncate">{item.artists}</p>}
      </div>
    ))}
  </div>
)

export function formatDuration(ms: number): string {
  const minutes = Math.floor(ms / 60000)
  const seconds = Math.floor((ms % 60000) / 1000)
  return `${minutes}:${seconds.toString().padStart(2, '0')}`
}

export default SearchView