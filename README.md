# Revera Player

A modern, Spotify-centric music player for Windows with YouTube Music integration and lossless downloads via Mornye.

## Features

- **Spotify Integration**: Full access to your playlists, library, and recommendations via OAuth2 PKCE
- **YouTube Music**: Browse and search YouTube Music catalog using InnerTube API
- **Lossless Downloads**: Download FLAC/Hi-Res audio via Mornye (Tidal, Qobuz, Deezer providers)
- **Local Playback**: High-quality audio engine with rodio + symphonia
- **Equalizer**: 10-band EQ with presets
- **Crossfade & Gapless**: Smooth transitions between tracks
- **Lyrics**: Synced lyrics support
- **Extensions**: JavaScript sandbox for custom sources (Revera-style)
- **Native Windows App**: Built with Tauri 2, Rust, and React

## Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                    Revera Player (Tauri 2)                     │
├─────────────────────────────────────────────────────────────────┤
│  Frontend (React + TypeScript + Tailwind)                      │
│  ├─ Sidebar: Library, Playlists, Sources                       │
│  ├─ Home: Recent, Made for You, Playlists                      │
│  ├─ Search: Spotify + YouTube Music unified                    │
│  ├─ Player: Queue, EQ, Lyrics, Controls                        │
│  └─ Settings: Accounts, Downloads, Playback, Appearance        │
├─────────────────────────────────────────────────────────────────┤
│  Backend (Rust)                                                │
│  ├─ SpotifyAuth: PKCE OAuth2 flow                              │
│  ├─ YTMusicClient: InnerTube API (cookies + SAPISIDHASH)       │
│  ├─ MornyeClient: REST API to local Mornye sidecar             │
│  ├─ AudioEngine: rodio + symphonia + rubato (resampling)       │
│  ├─ Database: SQLite + sqlx (playlists, tracks, history)       │
│  ├─ ExtensionHost: QuickJS sandbox (Revera-compatible)         │
│  └─ MornyeSidecar: Process manager for `mornye --web`          │
└─────────────────────────────────────────────────────────────────┘
```

## Prerequisites

- **Rust** (latest stable): `https://rustup.rs/`
- **Node.js** (LTS): `https://nodejs.org/`
- **Windows 10/11** with WebView2 (included in Windows 11, installable on 10)
- **Mornye-Python** (for downloads): `pip install mornye` or download binary

## Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/revera-player
cd revera-player

# Install frontend dependencies
npm install

# Install Rust dependencies (automatic with cargo)
# Build the app
npm run tauri build
```

## Development

```bash
# Start development server (frontend + backend)
npm run tauri dev

# Frontend only
npm run dev

# Backend only (Rust)
cd src-tauri && cargo run
```

## Configuration

### Spotify Setup
1. Go to [Spotify Developer Dashboard](https://developer.spotify.com/dashboard)
2. Create a new application
3. Set Redirect URI: `http://127.0.0.1:8888/callback`
4. Copy Client ID and Client Secret to Settings → Accounts

### YouTube Music
- Sign in at `music.youtube.com` in your browser
- Export cookies (using browser extension) and paste in Settings → Accounts
- Or enable auto-signin to use browser cookies

### Mornye (Lossless Downloads)
```bash
# Install Mornye
pip install mornye

# Or download binary from GitHub releases
# The app will auto-download if not found

# Install extensions for providers (Tidal, Qobuz, Deezer)
mornye ext install tidal-web
mornye ext install qobuz-web
mornye ext install deezer-web
```

## Project Structure

```
revera-player/
├── src/                          # Frontend (React)
│   ├── components/               # UI Components
│   │   ├── views/               # Page views (Home, Search, Library, etc.)
│   │   ├── Sidebar.tsx
│   │   ├── PlayerBar.tsx
│   │   └── TitleBar.tsx
│   ├── store/                   # Zustand stores
│   │   ├── authStore.ts
│   │   ├── playbackStore.ts
│   │   ├── libraryStore.ts
│   │   └── settingsStore.ts
│   ├── hooks/                   # Custom React hooks
│   ├── services/                # API services (optional)
│   ├── types/                   # TypeScript types
│   ├── utils/                   # Utilities
│   ├── App.tsx
│   ├── main.tsx
│   └── index.css
├── src-tauri/                    # Backend (Rust)
│   ├── src/
│   │   ├── main.rs              # Entry point
│   │   ├── commands.rs          # Tauri command handlers
│   │   ├── database.rs          # SQLite + sqlx
│   │   ├── audio.rs             # Audio engine
│   │   ├── spotify_auth.rs      # Spotify OAuth2 PKCE
│   │   ├── ytmusic.rs           # YouTube Music InnerTube
│   │   ├── mornye.rs            # Mornye REST client
│   │   ├── extensions.rs        # QuickJS extension host
│   │   ├── sidecar.rs           # Mornye process manager
│   │   ├── settings.rs          # Settings management
│   │   ├── library.rs           # Library management
│   │   ├── playback.rs          # Playback controller
│   │   └── error.rs             # Error types
│   ├── migrations/              # SQL migrations
│   ├── Cargo.toml
│   └── tauri.conf.json
├── public/                       # Static assets
├── package.json
├── vite.config.ts
├── tailwind.config.js
└── tsconfig.json
```

## Extension System

Extensions are JavaScript modules running in a QuickJS sandbox, compatible with Revera/Mornye extension API:

```json
// manifest.json
{
  "id": "com.example.mysource",
  "name": "My Music Source",
  "version": "1.0.0",
  "actions": [
    { "name": "audio.source", "why": "Stream audio from my service" },
    { "name": "download.source", "why": "Download from my service" },
    { "name": "network", "hosts": ["api.example.com"], "why": "API access" }
  ]
}
```

```javascript
// main.js
myspoti.provide('audio-source', function(track) {
  // Return audio URL for streaming
  return { url: 'https://example.com/stream/' + track.id };
});

myspoti.provide('download-source', function(track, quality) {
  // Return download URLs
  return [{ url: 'https://example.com/download/' + track.id, format: 'flac' }];
});
```

Place extensions in `%APPDATA%/Revera Player/extensions/`

## Keyboard Shortcuts

| Shortcut | Action |
|----------|--------|
| `Space` | Play/Pause |
| `→` | Next track |
| `←` | Previous track |
| `↑/↓` | Volume up/down |
| `M` | Mute |
| `S` | Toggle shuffle |
| `R` | Cycle repeat mode |
| `Ctrl+L` | Focus search |
| `Ctrl+K` | Command palette (planned) |

## License

GPL-3.0 - Based on Revera/Orpheon/Myspoti (GPL-3.0) and Mornye-Python (GPL-3.0)

## Credits

- **Revera/Orpheon/Myspoti** - Architecture inspiration, extension system, YTMusic InnerTube implementation
- **Mornye-Python** - Lossless download backend via Tidal/Qobuz/Deezer
- **Tauri** - Native app framework
- **rodio/symphonia** - Audio playback
- **Spotify Web API** - Music metadata and playback
- **YouTube Music (InnerTube)** - Additional catalog

## Contributing

1. Fork the repository
2. Create a feature branch
3. Make your changes
4. Run tests: `cargo test` and `npm test`
5. Submit a pull request

## Roadmap

- [ ] Spotify Connect support
- [ ] Lyrics providers (Genius, LRCLIB, etc.)
- [ ] Smart shuffle / AutoMix
- [ ] Mobile companion app
- [ ] Last.fm scrobbling
- [ ] Discord Rich Presence
- [ ] More audio format support (DSD, MQA)
- [ ] Plugin/extension marketplace