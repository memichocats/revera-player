/**
 * Playback sources, modelled after Revera's "Fuente" picker.
 *
 * Revera offers several engines (the account's own Spotify player, plus bridges
 * that fetch lossless audio elsewhere) and the user picks which one plays. This
 * app only has a local engine today, so `local` is the sole one with `available:
 * true`; the rest are declared so the UI, the settings and the persistence layer
 * all have the shape they need, and flipping one to `true` is all it takes once
 * its engine lands.
 */

export type PlaybackSourceId = 'local' | 'spotify' | 'flac-bridge' | 'lossless-flac' | 'culture'

export interface PlaybackSource {
  id: PlaybackSourceId
  /** Name shown in the picker. */
  name: string
  /** One line under the name, as Revera does. */
  detail: string
  /** False means the option shows but cannot be selected yet. */
  available: boolean
  /** Sound quality blurb, shown under "Calidad de sonido". */
  quality: string
}

export const PLAYBACK_SOURCES: PlaybackSource[] = [
  {
    id: 'local',
    name: 'Biblioteca local',
    detail: 'Reproduce tus archivos descargados',
    available: true,
    quality: 'Según el archivo · FLAC, MP3, AAC, Opus',
  },
  {
    id: 'spotify',
    name: 'Spotify',
    detail: 'El reproductor de tu cuenta',
    available: false,
    quality: 'Tidal · FLAC · 16-bit · 44.1 kHz',
  },
  {
    id: 'flac-bridge',
    name: 'FLAC Bridge Multi',
    detail: 'Busca el audio lossless en varios proveedores',
    available: false,
    quality: 'Tidal · FLAC · 16-bit · 44.1 kHz',
  },
  {
    id: 'lossless-flac',
    name: 'Lossless FLAC',
    detail: 'Un solo proveedor lossless',
    available: false,
    quality: 'FLAC sin pérdida',
  },
  {
    id: 'culture',
    name: 'Culture',
    detail: 'Fuente comunitaria',
    available: false,
    quality: 'Variable',
  },
]

export const DEFAULT_SOURCE: PlaybackSourceId = 'local'

export function getSource(id: PlaybackSourceId): PlaybackSource {
  return PLAYBACK_SOURCES.find((s) => s.id === id) ?? PLAYBACK_SOURCES[0]
}