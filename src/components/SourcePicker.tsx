import React from 'react'
import { Check, Music2 } from 'lucide-react'
import { PLAYBACK_SOURCES, PlaybackSourceId } from '../playbackSources'

interface SourcePickerProps {
  value: PlaybackSourceId
  onChange: (id: PlaybackSourceId) => void
}

/**
 * Revera's "Fuente" sheet: which engine plays what you ask for. Options whose
 * engine is not wired up yet are listed but disabled, with a note saying so.
 */
export const SourcePicker: React.FC<SourcePickerProps> = ({ value, onChange }) => {
  const active = PLAYBACK_SOURCES.find((s) => s.id === value)

  return (
    <div className="space-y-6">
      <div>
        <h3 className="text-lg font-semibold text-white mb-1">Calidad de sonido</h3>
        <p className="text-sm text-green-500">
          Reproduciendo ahora: {active ? active.quality : '—'}
        </p>
      </div>

      <div>
        <h4 className="text-base font-semibold text-white mb-2">Fuente</h4>
        <p className="text-sm text-gray-400 mb-4">
          Reproduce esta canción y las siguientes desde la fuente que elijas. Tu elección se
          guarda en Ajustes.
        </p>

        <div className="space-y-1" role="radiogroup" aria-label="Fuente de reproducción">
          {PLAYBACK_SOURCES.map((source) => {
            const selected = source.id === value
            return (
              <button
                key={source.id}
                role="radio"
                aria-checked={selected}
                disabled={!source.available}
                onClick={() => onChange(source.id)}
                className={`w-full flex items-start gap-3 rounded-lg p-3 text-left transition-colors ${
                  selected
                    ? 'bg-white/5'
                    : source.available
                      ? 'hover:bg-white/5'
                      : 'opacity-50 cursor-not-allowed'
                }`}
              >
                <span
                  className={`mt-0.5 flex h-5 w-5 flex-none items-center justify-center rounded-full border ${
                    selected ? 'border-green-500' : 'border-gray-500'
                  }`}
                >
                  {selected && <span className="h-2.5 w-2.5 rounded-full bg-green-500" />}
                </span>

                <span className="min-w-0 flex-1">
                  <span
                    className={`block text-sm font-medium ${
                      selected ? 'text-green-500' : 'text-white'
                    }`}
                  >
                    {source.name}
                  </span>
                  <span className="block text-xs text-gray-400">{source.detail}</span>
                  {!source.available && (
                    <span className="mt-1 inline-flex items-center gap-1 text-xs text-gray-500">
                      <Music2 className="h-3 w-3" />
                      Todavía no disponible en esta versión
                    </span>
                  )}
                </span>

                {selected && <Check className="mt-0.5 h-4 w-4 flex-none text-green-500" />}
              </button>
            )
          })}
        </div>
      </div>
    </div>
  )
}

export default SourcePicker