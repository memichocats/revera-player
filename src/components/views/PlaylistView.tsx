import React, { useEffect, useState } from 'react'
import { useParams, Link } from 'react-router-dom'
import { invoke } from '@tauri-apps/api/core'
import { 
  Play, Shuffle, Heart, Download, MoreHorizontal, ChevronLeft, 
  Clock, Music, ListMusic, Plus, Edit, Share2, Trash2, Check
} from 'lucide-react'
import { useLibraryStore, Playlist, Track, TrackWire, toTrack } from '../../store/libraryStore'
import { usePlaybackStore } from '../../store/playbackStore'
import { formatDuration } from './SearchView'

interface PlaylistDetail extends Playlist {
  tracks: Track[]
  owner?: { name: string; id: string }
}

export const PlaylistView: React.FC = () => {
  const { id } = useParams<{ id: string }>()
  const [playlist, setPlaylist] = useState<PlaylistDetail | null>(null)
  const [loading, setLoading] = useState(true)
  const [editing, setEditing] = useState(false)
  const [editName, setEditName] = useState('')
  const [editDescription, setEditDescription] = useState('')
  
  const { getPlaylistTracks } = useLibraryStore()
  const { play, addToQueue, queue } = usePlaybackStore()

  useEffect(() => {
    if (id) loadPlaylist()
  }, [id])

  const loadPlaylist = async () => {
    if (!id) return
    setLoading(true)
    try {
      const tracks = (await invoke<TrackWire[]>('library_get_playlist_tracks', { playlist_id: id })).map(toTrack)
      // For now, create mock playlist detail
      setPlaylist({
        id,
        name: 'Playlist',
        description: 'Descripción',
        source: 'local',
        sourceId: id,
        coverUrl: undefined,
        trackCount: tracks.length,
        isPublic: false,
        isCollaborative: false,
        createdAt: new Date().toISOString(),
        updatedAt: new Date().toISOString(),
        tracks,
      })
    } catch (error) {
      console.error('Failed to load playlist:', error)
    } finally {
      setLoading(false)
    }
  }

  const handlePlay = () => {
    if (playlist) play(undefined, `playlist:${playlist.id}`)
  }

  const handleShufflePlay = () => {
    // Would need shuffle parameter
    play(undefined, `playlist:${playlist?.id}`)
  }

  const handleTrackClick = (track: Track, index: number) => {
    // Play from this track
    play(track.id, `playlist:${playlist?.id}`)
  }

  const handleQueueTrack = (track: Track) => {
    addToQueue(track.sourceUri || '')
  }

  if (loading) {
    return (
      <div className="flex-1 flex items-center justify-center">
        <div className="spinner"></div>
      </div>
    )
  }

  if (!playlist) {
    return (
      <div className="flex-1 flex items-center justify-center text-center">
        <div className="w-24 h-24 mx-auto mb-6 rounded-full bg-gray-800 flex items-center justify-center">
          <Music className="w-12 h-12 text-gray-600" />
        </div>
        <h2 className="text-xl font-semibold text-white mb-2">Playlist no encontrada</h2>
        <p className="text-gray-400">La playlist solicitada no existe</p>
      </div>
    )
  }

  return (
    <div className="flex-1 flex flex-col overflow-hidden">
      {/* Playlist Header */}
      <div className="relative">
        <div className="absolute inset-0 bg-gradient-to-b from-gray-900/50 to-gray-900 z-0" />
        <div className="relative z-10 p-6 lg:p-12">
          <div className="max-w-7xl mx-auto flex flex-col lg:flex-row gap-8 items-start lg:items-end">
            {/* Cover Art */}
            <div className="flex-shrink-0 w-64 h-64 lg:w-80 lg:h-80">
              {playlist.coverUrl ? (
                <img src={playlist.coverUrl} alt={playlist.name} className="w-full h-full rounded-lg shadow-2xl object-cover" />
              ) : (
                <div className="w-full h-full rounded-lg bg-gradient-to-br from-green-500/30 to-purple-500/30 flex items-center justify-center shadow-2xl">
                  <ListMusic className="w-24 h-24 text-green-400" />
                </div>
              )}
            </div>

            {/* Info */}
            <div className="flex-1 min-w-0 text-center lg:text-left">
              <div className="flex items-center gap-2 mb-3">
                <span className="px-3 py-1 bg-green-500/20 text-green-400 rounded-full text-xs font-medium uppercase tracking-wider">
                  {playlist.source.toUpperCase()}
                </span>
                {playlist.isCollaborative && (
                  <span className="px-3 py-1 bg-purple-500/20 text-purple-400 rounded-full text-xs font-medium">
                    Colaborativa
                  </span>
                )}
              </div>

              <h1 className="text-4xl lg:text-5xl font-bold text-white mb-3 truncate">{playlist.name}</h1>
              
              {playlist.description && (
                <p className="text-gray-400 mb-4 max-w-2xl">{playlist.description}</p>
              )}

              <div className="flex flex-wrap items-center gap-4 text-sm text-gray-400 mb-6">
                <span>{playlist.trackCount} canciones</span>
                <span>•</span>
                <span>{playlist.tracks.reduce((acc, t) => acc + (t.durationMs || 0), 0)}</span>
              </div>

              {/* Action Buttons */}
              <div className="flex flex-wrap items-center gap-3">
                <button onClick={handlePlay} className="btn-primary px-6 py-3 text-lg">
                  <Play className="w-5 h-5 mr-2" />
                  Reproducir
                </button>
                <button onClick={handleShufflePlay} className="btn-secondary px-6 py-3 text-lg">
                  <Shuffle className="w-5 h-5 mr-2" />
                  Aleatorio
                </button>
                <button className="btn-ghost px-4 py-3">
                  <Heart className="w-5 h-5" />
                </button>
                <button className="btn-ghost px-4 py-3">
                  <Download className="w-5 h-5" />
                </button>
                <button className="btn-ghost px-4 py-3">
                  <MoreHorizontal className="w-5 h-5" />
                </button>
              </div>

              {editing && (
                <div className="mt-4 p-4 bg-gray-800/50 rounded-lg text-left">
                  <input
                    value={editName}
                    onChange={(e) => setEditName(e.target.value)}
                    placeholder="Nombre"
                    className="w-full px-4 py-2 bg-gray-700 border border-gray-600 rounded text-white mb-2"
                  />
                  <textarea
                    value={editDescription}
                    onChange={(e) => setEditDescription(e.target.value)}
                    placeholder="Descripción"
                    className="w-full px-4 py-2 bg-gray-700 border border-gray-600 rounded text-white mb-2"
                    rows={2}
                  />
                  <div className="flex justify-end gap-2">
                    <button onClick={() => setEditing(false)} className="btn-secondary">Cancelar</button>
                    <button className="btn-primary">Guardar</button>
                  </div>
                </div>
              )}
            </div>
          </div>
        </div>
      </div>

      {/* Tracks List */}
      <div className="flex-1 overflow-y-auto p-6 lg:p-8 scrollbar-thin">
        <div className="max-w-7xl mx-auto">
          {/* Track Header */}
          <div className="flex items-center justify-between mb-4 px-4">
            <h2 className="text-lg font-semibold text-white">Canciones</h2>
            <div className="flex items-center gap-4 text-sm text-gray-400">
              <span>{playlist.trackCount} canciones</span>
              <span>•</span>
              <span>{formatDuration(playlist.tracks.reduce((acc, t) => acc + (t.durationMs || 0), 0))}</span>
            </div>
          </div>

          {/* Track Table */}
          <div className="overflow-x-auto">
            <table className="w-full text-left">
              <thead>
                <tr className="border-b border-gray-800">
                  <th className="pb-3 font-medium text-gray-400 w-12 text-center">#</th>
                  <th className="pb-3 font-medium text-gray-400">TÍTULO</th>
                  <th className="pb-3 font-medium text-gray-400 hidden md:table-cell">ÁLBUM</th>
                  <th className="pb-3 font-medium text-gray-400 hidden lg:table-cell">ARTISTA</th>
                  <th className="pb-3 font-medium text-gray-400 w-24 text-right">DURACIÓN</th>
                  <th className="pb-3 font-medium text-gray-400 w-12"></th>
                </tr>
              </thead>
              <tbody>
                {playlist.tracks.map((track, index) => (
                  <tr 
                    key={track.id} 
                    className="border-b border-gray-800/50 hover:bg-gray-800/50 cursor-pointer transition-colors"
                    onClick={() => handleTrackClick(track, index)}
                  >
                    <td className="py-3 text-gray-400 text-center">
                      <Play className="w-5 h-5 mx-auto text-green-500 opacity-0 group-hover:opacity-100 transition-opacity" />
                    </td>
                    <td className="py-3">
                      <div className="flex items-center gap-3">
                        {track.coverUrl && <img src={track.coverUrl} alt="" className="w-10 h-10 rounded object-cover" />}
                        <div className="min-w-0">
                          <span className="font-medium text-white truncate block">{track.title}</span>
                          {track.quality && (
                            <span className={`px-1.5 py-0.5 text-xs rounded ${
                              track.quality === 'FLAC' ? 'bg-green-500/20 text-green-400' :
                              track.quality?.includes('MP3') ? 'bg-blue-500/20 text-blue-400' :
                              'bg-gray-500/20 text-gray-400'
                            }`}>
                              {track.quality}
                            </span>
                          )}
                        </div>
                      </div>
                    </td>
                    <td className="py-3 text-gray-300 truncate max-w-xs hidden md:table-cell">{track.album}</td>
                    <td className="py-3 text-gray-400 truncate max-w-xs hidden lg:table-cell">{track.artists}</td>
                    <td className="py-3 text-gray-400 text-right pr-4">{track.durationMs ? formatDuration(track.durationMs) : '-'}</td>
                    <td className="py-3 text-right pr-4">
                      <button 
                        onClick={(e) => { e.stopPropagation(); handleQueueTrack(track) }}
                        className="p-1 text-gray-400 hover:text-white hover:bg-gray-800 rounded transition-colors"
                      >
                        <MoreHorizontal className="w-5 h-5" />
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>

          {playlist.tracks.length === 0 && (
            <div className="text-center py-16">
              <div className="w-24 h-24 mx-auto mb-6 rounded-full bg-gray-800 flex items-center justify-center">
                <Music className="w-12 h-12 text-gray-600" />
              </div>
              <h3 className="text-lg font-medium text-white mb-2">Esta playlist está vacía</h3>
              <p className="text-gray-400 mb-4">Agrega canciones para empezar a escuchar</p>
              <button className="btn-primary">
                <Plus className="w-4 h-4 mr-2" />
                Agregar canciones
              </button>
            </div>
          )}
        </div>
      </div>
    </div>
  )
}

export default PlaylistView