import React, { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { 
  Music, Download, Monitor, Shield, Terminal, 
  Globe, Palette, Save, RotateCcw, Key, 
  ChevronRight, Check, X, Loader2
} from 'lucide-react'
import { useSettingsStore, AppSettings, DownloadQuality, Theme } from '../../store/settingsStore'
import { Music2 } from 'lucide-react'
import SourcePicker from '../SourcePicker'
import { usePlaybackSourceStore } from '../../store/playbackSourceStore'
import { useAuthStore } from '../../store/authStore'

type SettingsTab = 'general' | 'accounts' | 'downloads' | 'playback' | 'appearance' | 'advanced'

const tabs: { id: SettingsTab; label: string; icon: React.ReactNode }[] = [
  { id: 'general', label: 'General', icon: <Music className="w-5 h-5" /> },
  { id: 'accounts', label: 'Cuentas', icon: <Key className="w-5 h-5" /> },
  { id: 'downloads', label: 'Descargas', icon: <Download className="w-5 h-5" /> },
  { id: 'playback', label: 'Reproducción', icon: <Monitor className="w-5 h-5" /> },
  { id: 'appearance', label: 'Apariencia', icon: <Palette className="w-5 h-5" /> },
  { id: 'advanced', label: 'Avanzado', icon: <Terminal className="w-5 h-5" /> },
]

const downloadQualities: { value: DownloadQuality; label: string; description: string }[] = [
  { value: 'hi-res', label: 'Hi-Res (24-bit/96kHz+)', description: 'Máxima calidad disponible' },
  { value: 'cd', label: 'CD Quality (16-bit/44.1kHz FLAC)', description: 'Calidad estándar sin pérdida' },
  { value: 'small', label: 'Comprimido (AAC/MP3)', description: 'Archivos más pequeños' },
  { value: 'mp3_320', label: 'MP3 320 kbps', description: 'Alta calidad MP3' },
  { value: 'mp3_256', label: 'MP3 256 kbps', description: 'Buena calidad MP3' },
  { value: 'mp3_128', label: 'MP3 128 kbps', description: 'Calidad básica MP3' },
]

const themes: { value: Theme; label: string; icon: React.ReactNode }[] = [
  { value: 'dark', label: 'Oscuro', icon: <Monitor className="w-4 h-4" /> },
  { value: 'light', label: 'Claro', icon: <Globe className="w-4 h-4" /> },
  { value: 'system', label: 'Sistema', icon: <ChevronRight className="w-4 h-4" /> },
]

export const SettingsView: React.FC = () => {
  const [activeTab, setActiveTab] = useState<SettingsTab>('general')
  const [saving, setSaving] = useState(false)
  
  const { settings, updateSetting, loadSettings, resetToDefaults, exportSettings, importSettings } = useSettingsStore()
  const { source, setSource } = usePlaybackSourceStore()
  const { authenticated, login, logout } = useAuthStore()

  const handleSave = async () => {
    setSaving(true)
    // Settings are auto-saved via updateSetting
    setSaving(false)
  }

  const handleFileImport = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    if (file) {
      importSettings(file)
      e.target.value = ''
    }
  }

  const renderGeneral = () => (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Music className="w-5 h-5 text-green-500" />
          Comportamiento general
        </h3>
        <div className="space-y-4">
          <SettingToggle
            label="Importar playlists de Spotify automáticamente"
            description="Sincroniza tus playlists de Spotify al iniciar la app"
            value={settings.autoImportSpotify}
            onChange={(v) => updateSetting('autoImportSpotify', v)}
          />
          <SettingToggle
            label="Sincronizar al iniciar"
            description="Actualiza la biblioteca al abrir la aplicación"
            value={settings.syncOnStartup}
            onChange={(v) => updateSetting('syncOnStartup', v)}
          />
          <SettingToggle
            label="Monitorizar descargas"
            description="Verifica automáticamente el estado de descargas en Mornye"
            value={settings.monitorDownloads}
            onChange={(v) => updateSetting('monitorDownloads', v)}
          />
          <SettingToggle
            label="Iniciar Mornye automÃ¡ticamente"
            description="Inicia el servidor Mornye local al abrir la app"
            value={settings.autoStartMornye}
            onChange={(v) => updateSetting('autoStartMornye', v)}
          />
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Globe className="w-5 h-5 text-green-500" />
          Idioma y región
        </h3>
        <div className="space-y-4">
          <SettingSelect
            label="Idioma"
            value={settings.language}
            options={[
              { value: 'en', label: 'English' },
              { value: 'es', label: 'Español' },
              { value: 'fr', label: 'Français' },
              { value: 'de', label: 'Deutsch' },
              { value: 'it', label: 'Italiano' },
              { value: 'pt', label: 'Português' },
              { value: 'ja', label: '日本語' },
              { value: 'ko', label: '한국어' },
            ]}
            onChange={(v) => updateSetting('language', v)}
          />
        </div>
      </section>
    </div>
  )

  const renderAccounts = () => {
  const [ytmusicLoading, setYtmusicLoading] = useState(false);
  const [ytmusicAuth, setYtmusicAuth] = useState<{authenticated: boolean} | null>(null);
  
  useEffect(() => {
    // Load YTMusic auth status
    invoke<{authenticated: boolean}>('ytmusic_get_auth_status')
      .then(setYtmusicAuth)
      .catch(() => setYtmusicAuth({authenticated: false}));
  }, []);

  const handleYTMusicLogin = async () => {
    setYtmusicLoading(true);
    try {
      await invoke('ytmusic_login');
      const status = await invoke<{authenticated: boolean}>('ytmusic_get_auth_status');
      setYtmusicAuth(status);
    } catch (error) {
      console.error('YTMusic login failed:', error);
    } finally {
      setYtmusicLoading(false);
    }
  };

  const handleYTMusicLogout = async () => {
    try {
      await invoke('ytmusic_logout');
      setYtmusicAuth({authenticated: false});
    } catch (error) {
      console.error('YTMusic logout failed:', error);
    }
  };

  return (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Key className="w-5 h-5 text-green-500" />
          Spotify
        </h3>
        <div className="space-y-4">
          {authenticated ? (
            <div className="bg-gray-800/50 rounded-xl p-4">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-4">
                  <div className="w-12 h-12 rounded-full bg-green-500/20 flex items-center justify-center">
                    <Music className="w-6 h-6 text-green-500" />
                  </div>
                  <div>
                    <p className="font-medium text-white">Conectado como</p>
                    <p className="text-gray-400 text-sm">{settings.spotifyClientId || 'Usuario'}</p>
                  </div>
                </div>
                <button onClick={logout} className="btn-secondary">Desconectar</button>
              </div>
            </div>
          ) : (
            <div className="bg-gray-800/50 rounded-xl p-6 text-center">
              <Music className="w-16 h-16 mx-auto mb-4 text-gray-600" />
              <h4 className="text-lg font-medium text-white mb-2">Conecta tu cuenta de Spotify</h4>
              <p className="text-gray-400 mb-4">Accede a tus playlists, biblioteca y recomendaciones</p>
              <button onClick={login} className="btn-primary">
                <Music className="w-4 h-4 mr-2" />
                Conectar con Spotify
              </button>
            </div>
          )}
          
          <SettingInput
            label="Client ID"
            placeholder="Tu Spotify Client ID"
            value={settings.spotifyClientId}
            onChange={(v) => updateSetting('spotifyClientId', v)}
            type="password"
          />
          <SettingInput
            label="Client Secret"
            placeholder="Tu Spotify Client Secret"
            value={settings.spotifyClientSecret}
            onChange={(v) => updateSetting('spotifyClientSecret', v)}
            type="password"
          />
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Music className="w-5 h-5 text-red-500" />
          YouTube Music
        </h3>
        <div className="space-y-4">
          {ytmusicAuth?.authenticated ? (
            <div className="bg-gray-800/50 rounded-xl p-4">
              <div className="flex items-center justify-between">
                <div className="flex items-center gap-4">
                  <div className="w-12 h-12 rounded-full bg-red-500/20 flex items-center justify-center">
                    <Music className="w-6 h-6 text-red-500" />
                  </div>
                  <div>
                    <p className="font-medium text-white">Conectado a YouTube Music</p>
                    <p className="text-gray-400 text-sm">Listo para buscar y reproducir</p>
                  </div>
                </div>
                <button 
                  onClick={handleYTMusicLogout} 
                  className="btn-secondary"
                  disabled={ytmusicLoading}
                >
                  Desconectar
                </button>
              </div>
            </div>
          ) : (
            <div className="bg-gray-800/50 rounded-xl p-6 text-center">
              <Music className="w-16 h-16 mx-auto mb-4 text-gray-600" />
              <h4 className="text-lg font-medium text-white mb-2">Conecta YouTube Music</h4>
              <p className="text-gray-400 mb-4">Busca en el catálogo completo de YouTube Music</p>
              <button 
                onClick={handleYTMusicLogin} 
                className="btn-primary"
                disabled={ytmusicLoading}
              >
                <Music className="w-4 h-4 mr-2" />
                {ytmusicLoading ? 'Iniciando sesión...' : 'Iniciar sesión en YouTube Music'}
              </button>
            </div>
          )}
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Terminal className="w-5 h-5 text-blue-500" />
          Mornye
        </h3>
        <div className="space-y-4">
          <SettingInput
            label="URL de la API"
            placeholder="http://127.0.0.1:8000/api/v1"
            value={settings.mornyeApiUrl}
            onChange={(v) => updateSetting('mornyeApiUrl', v)}
          />
          <SettingToggle
            label="Auto-iniciar Mornye"
            description="Inicia el servidor local automáticamente"
            value={settings.mornyeAutoStart}
            onChange={(v) => updateSetting('mornyeAutoStart', v)}
          />
        </div>
      </section>
    </div>
  )
  }

  const renderDownloads = () => (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Download className="w-5 h-5 text-green-500" />
          Calidad de descarga
        </h3>
        <div className="space-y-3">
          {downloadQualities.map(q => (
            <label key={q.value} className="flex items-center gap-4 p-4 bg-gray-800/50 rounded-xl cursor-pointer hover:bg-gray-800 transition-colors">
              <input
                type="radio"
                name="downloadQuality"
                value={q.value}
                checked={settings.downloadQuality === q.value}
                onChange={(e) => updateSetting('downloadQuality', e.target.value as DownloadQuality)}
                className="w-4 h-4 accent-green-500"
              />
              <div className="flex-1">
                <p className="font-medium text-white">{q.label}</p>
                <p className="text-sm text-gray-400">{q.description}</p>
              </div>
              {settings.downloadQuality === q.value && <Check className="w-5 h-5 text-green-500" />}
            </label>
          ))}
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4">Opciones de descarga</h3>
        <div className="space-y-4">
          <SettingInput
            label="Carpeta de descargas"
            placeholder="Ruta donde guardar archivos"
            value={settings.downloadDirectory}
            onChange={(v) => updateSetting('downloadDirectory', v)}
          />
          <SettingToggle
            label="Insertar carátula en archivos"
            description="Añade la portada del álbum como metadata"
            value={settings.downloadEmbedArtwork}
            onChange={(v) => updateSetting('downloadEmbedArtwork', v)}
          />
          <SettingToggle
            label="Crear carpetas por playlist"
            description="Organiza descargas en subcarpetas por playlist"
            value={settings.downloadCreatePlaylistFolders}
            onChange={(v) => updateSetting('downloadCreatePlaylistFolders', v)}
          />
          <SettingToggle
            label="Organizar por artista"
            description="Crea estructura Artista/Ãlbum/CanciÃ³n"
            value={settings.downloadOrganizeByArtist}
            onChange={(v) => updateSetting('downloadOrganizeByArtist', v)}
          />
        </div>
      </section>
    </div>
  )

  const renderPlayback = () => (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4">Calidad y efectos</h3>
        <div className="space-y-4">
          <SettingToggle
            label="Crossfade"
            description="TransiciÃ³n suave entre canciones"
            value={settings.gaplessPlayback}
            onChange={(v) => updateSetting('gaplessPlayback', v)}
          />
          <SettingToggle
            label="Normalización de volumen"
            description="Equaliza el volumen entre pistas"
            value={settings.normalization}
            onChange={(v) => updateSetting('normalization', v)}
          />
          <SettingToggle
            label="Saltar silencios"
            description="Omite partes silenciosas al inicio/final"
            value={settings.skipSilence}
            onChange={(v) => updateSetting('skipSilence', v)}
          />
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4">Ecualizador</h3>
        <div className="space-y-4">
          <SettingToggle
            label="Activar ecualizador"
            value={settings.equalizerEnabled}
            onChange={(v) => updateSetting('equalizerEnabled', v)}
          />
          <SettingSelect
            label="Preajuste"
            value={settings.equalizerPreset}
            options={['Flat', 'Bass Boost', 'Treble Boost', 'Vocal', 'Rock', 'Electronic', 'Classical', 'Pop', 'Acoustic'].map(p => ({ value: p, label: p }))}
            onChange={(v) => updateSetting('equalizerPreset', v)}
            disabled={!settings.equalizerEnabled}
          />
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4">Velocidad de reproducción</h3>
        <SettingSlider
          label={`${settings.playbackSpeed}x`}
          value={settings.playbackSpeed}
          min={0.5}
          max={2}
          step={0.1}
          onChange={(v) => updateSetting('playbackSpeed', v)}
        />
      </section>
    </div>
  )

  const renderAppearance = () => (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Palette className="w-5 h-5 text-green-500" />
          Tema
        </h3>
        <div className="grid grid-cols-3 gap-4">
          {themes.map(theme => (
            <label key={theme.value} className={`relative p-4 rounded-xl cursor-pointer transition-colors ${
              settings.theme === theme.value
                ? 'bg-green-500/20 border border-green-500'
                : 'bg-gray-800/50 hover:bg-gray-800 border border-transparent'
            }`}>
              <input
                type="radio"
                name="theme"
                value={theme.value}
                checked={settings.theme === theme.value}
                onChange={(e) => updateSetting('theme', e.target.value as Theme)}
                className="sr-only"
              />
              <div className="flex flex-col items-center gap-2">
                <div className="w-12 h-12 rounded-lg flex items-center justify-center bg-gray-700">
                  {theme.icon}
                </div>
                <span className="font-medium text-white">{theme.label}</span>
              </div>
              {settings.theme === theme.value && (
                <div className="absolute top-2 right-2 w-5 h-5 bg-green-500 rounded-full flex items-center justify-center">
                  <Check className="w-3 h-3 text-black" />
                </div>
              )}
            </label>
          ))}
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4">Otras opciones</h3>
        <div className="space-y-4">
          <SettingToggle
            label="Modo compacto"
            description="Reduce el espaciado para ver mÃ¡s contenido"
            value={settings.compactMode}
            onChange={(v) => updateSetting('compactMode', v)}
          />
          <SettingToggle
            label="Mostrar letras"
            value={settings.showLyrics}
            onChange={(v) => updateSetting('showLyrics', v)}
          />
          <SettingToggle
            label="Mostrar visualizador"
            value={settings.showVisualizer}
            onChange={(v) => updateSetting('showVisualizer', v)}
          />
        </div>
      </section>
    </div>
  )

  const renderAdvanced = () => (
    <div className="space-y-6">
      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Music2 className="w-5 h-5 text-green-500" />
          Reproducción
        </h3>
        <SourcePicker value={source} onChange={setSource} />
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <Shield className="w-5 h-5 text-green-500" />
          Privacidad y datos
        </h3>
        <div className="space-y-4">
          <SettingToggle
            label="Telemetría anónima"
            description="Ayuda a mejorar la app enviando datos de uso anÃ³nimos"
            value={settings.enableTelemetry}
            onChange={(v) => updateSetting('enableTelemetry', v)}
          />
          <SettingToggle
            label="Verificar actualizaciones automÃ¡ticamente"
            value={settings.checkUpdates}
            onChange={(v) => updateSetting('checkUpdates', v)}
          />
          <SettingSelect
            label="Nivel de registro"
            value={settings.logLevel}
            options={['debug', 'info', 'warn', 'error'].map(l => ({ value: l, label: l }))}
            onChange={(v) => updateSetting('logLevel', v)}
          />
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4 flex items-center gap-2">
          <RotateCcw className="w-5 h-5 text-green-500" />
          Restablecer e importar/exportar
        </h3>
        <div className="space-y-4">
          <button onClick={exportSettings} className="w-full btn-secondary justify-start">
            <Save className="w-4 h-4 mr-2" />
            Exportar configuración
          </button>
          <div className="relative">
            <button className="w-full btn-secondary justify-start">
              <RotateCcw className="w-4 h-4 mr-2" />
              Importar configuración
            </button>
            <input
              type="file"
              accept=".json"
              onChange={handleFileImport}
              className="absolute inset-0 opacity-0 cursor-pointer"
            />
          </div>
          <button onClick={() => resetToDefaults()} className="w-full btn-secondary justify-start text-red-400 hover:text-red-300 border-red-500/50 hover:border-red-500">
            <X className="w-4 h-4 mr-2" />
            Restablecer a valores predeterminados
          </button>
        </div>
      </section>

      <section>
        <h3 className="text-lg font-semibold text-white mb-4">Información de la aplicación</h3>
        <div className="bg-gray-800/50 rounded-xl p-4 space-y-2 text-sm">
          <div className="flex justify-between">
            <span className="text-gray-400">Versión</span>
            <span className="text-white">0.1.0</span>
          </div>
          <div className="flex justify-between">
            <span className="text-gray-400">Licencia</span>
            <span className="text-white">GPL-3.0</span>
          </div>
          <div className="flex justify-between">
            <span className="text-gray-400">Motor de audio</span>
            <span className="text-white">rodio + symphonia</span>
          </div>
          <div className="flex justify-between">
            <span className="text-gray-400">Framework</span>
            <span className="text-white">Tauri 2 + React</span>
          </div>
        </div>
      </section>
    </div>
  )

  const renderTab = () => {
    switch (activeTab) {
      case 'general': return renderGeneral()
      case 'accounts': return renderAccounts()
      case 'downloads': return renderDownloads()
      case 'playback': return renderPlayback()
      case 'appearance': return renderAppearance()
      case 'advanced': return renderAdvanced()
    }
  }

  return (
    <div className="flex-1 flex flex-col overflow-hidden">
      <div className="p-6 border-b border-gray-800">
        <h1 className="text-2xl font-bold text-white">Ajustes</h1>
        <p className="text-gray-400 text-sm">Configura tu experiencia de reproducción</p>
      </div>

      <div className="flex-1 flex overflow-hidden">
        {/* Sidebar Navigation */}
        <nav className="w-48 lg:w-56 bg-gray-900/50 border-r border-gray-800 flex-shrink-0 overflow-y-auto scrollbar-thin py-4">
          <ul className="px-3 space-y-1" role="tablist">
            {tabs.map(tab => (
              <li key={tab.id}>
                <button
                  onClick={() => setActiveTab(tab.id)}
                  role="tab"
                  aria-selected={activeTab === tab.id}
                  className={`w-full flex items-center gap-3 px-3 py-3 rounded-lg text-gray-300 hover:text-white hover:bg-gray-800 transition-colors ${
                    activeTab === tab.id ? 'bg-green-500/20 text-green-400 font-medium' : ''
                  }`}
                >
                  {tab.icon}
                  <span>{tab.label}</span>
                </button>
              </li>
            ))}
          </ul>
        </nav>

        {/* Content */}
        <div className="flex-1 overflow-y-auto p-6 lg:p-8 scrollbar-thin">
          <div className="max-w-3xl mx-auto">
            {renderTab()}
          </div>
        </div>
      </div>
    </div>
  )
}

// Setting Components
const SettingToggle: React.FC<{
  label: string
  description?: string
  value: boolean
  onChange: (value: boolean) => void
}> = ({ label, description, value, onChange }) => (
  <label className="flex items-center justify-between p-4 bg-gray-800/50 rounded-xl cursor-pointer hover:bg-gray-800 transition-colors">
    <div>
      <p className="font-medium text-white">{label}</p>
      {description && <p className="text-sm text-gray-400 mt-1">{description}</p>}
    </div>
    <button
      onClick={() => onChange(!value)}
      className={`relative w-11 h-6 rounded-full transition-colors ${value ? 'bg-green-500' : 'bg-gray-700'}`}
      aria-pressed={value}
    >
      <span className={`absolute top-0.5 transition-transform ${value ? 'translate-x-5' : 'translate-x-0.5'} w-5 h-5 rounded-full bg-white shadow`} />
    </button>
  </label>
)

const SettingInput: React.FC<{
  label: string
  placeholder?: string
  value: string
  onChange: (value: string) => void
  type?: string
  multiline?: boolean
  rows?: number
}> = ({ label, placeholder, value, onChange, type = 'text', multiline, rows }) => (
  <div className="p-4 bg-gray-800/50 rounded-xl">
    <label className="block text-sm font-medium text-gray-400 mb-2">{label}</label>
    {multiline ? (
      <textarea
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        rows={rows || 3}
        className="w-full px-4 py-3 bg-gray-700 border border-gray-600 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:border-green-500 resize-none"
      />
    ) : (
      <input
        type={type}
        value={value}
        onChange={(e) => onChange(e.target.value)}
        placeholder={placeholder}
        className="w-full px-4 py-3 bg-gray-700 border border-gray-600 rounded-lg text-white placeholder-gray-500 focus:outline-none focus:border-green-500"
      />
    )}
  </div>
)

const SettingSelect: React.FC<{
  label: string
  value: string
  options: { value: string; label: string }[]
  onChange: (value: string) => void
  disabled?: boolean
}> = ({ label, value, options, onChange, disabled }) => (
  <div className="p-4 bg-gray-800/50 rounded-xl">
    <label className="block text-sm font-medium text-gray-400 mb-2">{label}</label>
    <select
      value={value}
      onChange={(e) => onChange(e.target.value)}
      disabled={disabled}
      className="w-full px-4 py-3 bg-gray-700 border border-gray-600 rounded-lg text-white focus:outline-none focus:border-green-500 appearance-none"
    >
      {options.map(opt => (
        <option key={opt.value} value={opt.value}>{opt.label}</option>
      ))}
    </select>
  </div>
)

const SettingSlider: React.FC<{
  label: string
  value: number
  min: number
  max: number
  step: number
  onChange: (value: number) => void
}> = ({ label, value, min, max, step, onChange }) => (
  <div className="p-4 bg-gray-800/50 rounded-xl">
    <div className="flex items-center justify-between mb-2">
      <label className="text-sm font-medium text-gray-400">{label}</label>
      <span className="text-white font-mono">{value.toFixed(1)}x</span>
    </div>
    <input
      type="range"
      value={value}
      onChange={(e) => onChange(parseFloat(e.target.value))}
      min={min}
      max={max}
      step={step}
      className="w-full accent-green-500"
    />
  </div>
)

export default SettingsView
