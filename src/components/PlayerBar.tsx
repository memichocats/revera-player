import React, { useEffect, useRef, useState } from 'react'
import { usePlaybackStore } from '../store/playbackStore'
import { 
  Play, Pause, SkipBack, SkipForward, Shuffle, Repeat, 
  Volume2, VolumeX, Heart, ListMusic, Mic, MicOff,
  Maximize, Minimize, SlidersHorizontal
} from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'

export const PlayerBar: React.FC = () => {
  const { 
    state, 
    currentTrack, 
    queue, 
    play, 
    pause, 
    stop, 
    next, 
    previous, 
    seek, 
    setVolume, 
    setRepeat, 
    setShuffle,
    togglePlay,
    updateProgress,
    setPlaying
  } = usePlaybackStore()

  const [volume, setVolumeState] = useState(0.8)
  const [showVolumeSlider, setShowVolumeSlider] = useState(false)
  const [showLyrics, setShowLyrics] = useState(false)
  const [showQueue, setShowQueue] = useState(false)
  const progressRef = useRef<HTMLDivElement>(null)
  const volumeRef = useRef<HTMLDivElement>(null)

  // Sync volume with store
  useEffect(() => {
    setVolumeState(state.volume)
  }, [state.volume])

  const handleProgressClick = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!progressRef.current) return
    const rect = progressRef.current.getBoundingClientRect()
    const percent = (e.clientX - rect.left) / rect.width
    const positionMs = percent * state.durationMs
    seek(positionMs)
    updateProgress(positionMs, state.durationMs)
  }

  const handleVolumeClick = (e: React.MouseEvent<HTMLDivElement>) => {
    if (!volumeRef.current) return
    const rect = volumeRef.current.getBoundingClientRect()
    const percent = 1 - (e.clientY - rect.top) / rect.height
    const newVolume = Math.max(0, Math.min(1, percent))
    setVolume(newVolume)
    setVolumeState(newVolume)
  }

  const formatTime = (ms: number) => {
    const minutes = Math.floor(ms / 60000)
    const seconds = Math.floor((ms % 60000) / 1000)
    return `${minutes}:${seconds.toString().padStart(2, '0')}`
  }

  const progressPercent = state.durationMs > 0 ? (state.positionMs / state.durationMs) * 100 : 0

  return (
    <div className="fixed bottom-0 left-0 right-0 h-20 bg-gray-900/95 backdrop-blur-xl border-t border-gray-800 z-40 flex items-center justify-between px-4 gap-4">
      {/* Track Info */}
      <div className="flex items-center gap-4 min-w-0 flex-1">
        {currentTrack?.coverUrl ? (
          <img 
            src={currentTrack.coverUrl} 
            alt={currentTrack.title} 
            className="w-14 h-14 rounded-lg object-cover shadow-lg"
          />
        ) : (
          <div className="w-14 h-14 rounded-lg bg-gradient-to-br from-gray-700 to-gray-900 flex items-center justify-center shadow-lg">
            <Music className="w-6 h-6 text-gray-500" />
          </div>
        )}
        
        <div className="min-w-0 flex-1">
          <p className="text-sm font-medium text-white truncate">{currentTrack?.title || 'Nada reproduciéndose'}</p>
          <p className="text-xs text-gray-400 truncate">{currentTrack?.artists || 'Selecciona una canción'}</p>
        </div>

        <div className="flex items-center gap-2">
          <button className="p-2 rounded-full hover:bg-gray-800 text-gray-400 hover:text-white transition-colors" aria-label="Añadir a favoritos">
            <Heart className="w-5 h-5" />
          </button>
          <button className="p-2 rounded-full hover:bg-gray-800 text-gray-400 hover:text-white transition-colors" aria-label="Añadir a cola">
            <ListMusic className="w-5 h-5" />
          </button>
          <button className="p-2 rounded-full hover:bg-gray-800 text-gray-400 hover:text-white transition-colors" aria-label="Ver letra">
            <Mic className="w-5 h-5" />
          </button>
        </div>
      </div>

      {/* Playback Controls */}
      <div className="flex flex-col items-center gap-2 min-w-0 flex-1">
        <div className="flex items-center gap-4">
          <button 
            onClick={() => setShuffle(state.shuffle)}
            className={`p-2 rounded-full transition-colors ${state.shuffle ? 'text-green-500' : 'text-gray-400 hover:text-white'}`}
            aria-label={state.shuffle ? 'Desactivar aleatorio' : 'Activar aleatorio'}
          >
            <Shuffle className="w-5 h-5" />
          </button>
          
          <button 
            onClick={previous}
            className="p-2 rounded-full text-gray-400 hover:text-white transition-colors"
            aria-label="Anterior"
          >
            <SkipBack className="w-5 h-5" />
          </button>
          
          <button 
            onClick={state.playing ? pause : play}
            className="w-12 h-12 rounded-full bg-white text-black flex items-center justify-center hover:scale-105 transition-transform shadow-lg"
            aria-label={state.playing ? 'Pausar' : 'Reproducir'}
          >
            {state.playing ? (
              <Pause className="w-6 h-6" />
            ) : (
              <Play className="w-6 h-6 ml-1" />
            )}
          </button>
          
          <button 
            onClick={next}
            className="p-2 rounded-full text-gray-400 hover:text-white transition-colors"
            aria-label="Siguiente"
          >
            <SkipForward className="w-5 h-5" />
          </button>
          
          <button 
            onClick={() => setRepeat(state.repeatMode === 'off' ? 'all' : state.repeatMode === 'all' ? 'one' : 'off')}
            className={`p-2 rounded-full transition-colors ${state.repeatMode !== 'off' ? 'text-green-500' : 'text-gray-400 hover:text-white'}`}
            aria-label={`Repetir: ${state.repeatMode}`}
          >
            <Repeat className="w-5 h-5" />
            {state.repeatMode === 'one' && (
              <span className="absolute -top-1 -right-1 text-[10px] text-green-500">1</span>
            )}
          </button>
        </div>

        {/* Progress Bar */}
        <div className="w-full max-w-md flex items-center gap-3">
          <span className="text-xs text-gray-400 font-mono w-10 text-right">{formatTime(state.positionMs)}</span>
          <div 
            ref={progressRef}
            onClick={handleProgressClick}
            className="flex-1 h-1 bg-gray-700 rounded-full cursor-pointer relative overflow-hidden group"
          >
            <div 
              className="h-full bg-green-500 rounded-full transition-all duration-75 ease-out"
              style={{ width: `${progressPercent}%` }}
            />
            <div 
              className="absolute top-1/2 -translate-y-1/2 w-3 h-3 rounded-full bg-white shadow-lg opacity-0 group-hover:opacity-100 transition-opacity pointer-events-none"
              style={{ left: `${progressPercent}%`, transform: 'translate(-50%, -50%)' }}
            />
          </div>
          <span className="text-xs text-gray-400 font-mono w-10">{formatTime(state.durationMs)}</span>
        </div>
      </div>

      {/* Right Controls */}
      <div className="flex items-center gap-4 min-w-0 flex-1 justify-end">
        {/* Volume */}
        <div className="relative">
          <button
            onClick={() => setShowVolumeSlider(!showVolumeSlider)}
            className="p-2 rounded-full hover:bg-gray-800 text-gray-400 hover:text-white transition-colors"
            aria-label={volume === 0 ? 'Activar sonido' : 'Silenciar'}
          >
            {volume === 0 || state.volume === 0 ? (
              <VolumeX className="w-5 h-5" />
            ) : (
              <Volume2 className="w-5 h-5" />
            )}
          </button>
          
          {showVolumeSlider && (
            <div className="absolute bottom-full right-0 mb-2 p-2 bg-gray-900 rounded-lg shadow-lg border border-gray-800">
              <div 
                ref={volumeRef}
                onClick={handleVolumeClick}
                className="w-4 h-32 bg-gray-700 rounded-full relative cursor-pointer"
              >
                <div 
                  className="absolute bottom-0 left-0 right-0 bg-green-500 rounded-full transition-all duration-75"
                  style={{ height: `${volume * 100}%` }}
                />
                <div 
                  className="absolute left-1/2 -translate-x-1/2 w-5 h-5 rounded-full bg-white shadow-lg pointer-events-none"
                  style={{ bottom: `${volume * 100}%`, transform: 'translate(-50%, 50%)' }}
                />
              </div>
            </div>
          )}
        </div>

        {/* Additional Controls */}
        <div className="flex items-center gap-2">
          <button className="p-2 rounded-full hover:bg-gray-800 text-gray-400 hover:text-white transition-colors" aria-label="Ecualizador">
            <SlidersHorizontal className="w-5 h-5" />
          </button>
          <button className="p-2 rounded-full hover:bg-gray-800 text-gray-400 hover:text-white transition-colors" aria-label="Dispositivos">
            <Monitor className="w-5 h-5" />
          </button>
          <button className="p-2 rounded-full hover:bg-gray-800 text-gray-400 hover:text-white transition-colors" aria-label="Cola de reproducción" onClick={() => setShowQueue(!showQueue)}>
            <ListMusic className="w-5 h-5" />
          </button>
        </div>
      </div>

      {/* Queue Panel */}
      {showQueue && (
        <div className="fixed bottom-20 right-4 w-80 max-h-96 bg-gray-900 rounded-xl shadow-2xl border border-gray-800 z-50 overflow-hidden animate-slide-up">
          <div className="p-4 border-b border-gray-800 flex items-center justify-between">
            <h3 className="font-semibold text-white">Cola de reproducción</h3>
            <button onClick={() => setShowQueue(false)} className="p-1 rounded hover:bg-gray-800 text-gray-400 hover:text-white">
              <Minimize className="w-5 h-5" />
            </button>
          </div>
          <div className="max-h-64 overflow-y-auto scrollbar-thin">
            {queue.length === 0 ? (
              <div className="p-8 text-center text-gray-400">
                <ListMusic className="w-12 h-12 mx-auto mb-2 text-gray-600" />
                <p>La cola está vacía</p>
              </div>
            ) : (
              <ul>
                {queue.map((item, index) => (
                  <li key={item.id} className="px-4 py-2 hover:bg-gray-800/50 flex items-center gap-3 cursor-pointer border-b border-gray-800/50">
                    <span className="text-gray-400 text-sm w-6">{index + 1}</span>
                    {item.coverUrl && <img src={item.coverUrl} alt="" className="w-10 h-10 rounded object-cover" />}
                    <div className="flex-1 min-w-0">
                      <p className="text-sm font-medium text-white truncate">{item.title}</p>
                      <p className="text-xs text-gray-400 truncate">{item.artists}</p>
                    </div>
                  </li>
                ))}
              </ul>
            )}
          </div>
        </div>
      )}
    </div>
  )
}

// Need Music icon
import { Music, Monitor } from 'lucide-react'