# Changelog

All notable changes to Revera Player will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added
- Initial project structure with Tauri 2 + React + Rust
- Spotify OAuth2 PKCE authentication (embedded WebView)
- YouTube Music authentication via embedded WebView (no manual cookies)
- Mornye REST API client for lossless downloads
- YouTube Music InnerTube API client
- SQLite database with sqlx (playlists, tracks, history, download jobs)
- Audio engine with rodio + symphonia (FLAC, MP3, AAC, Opus, etc.)
- 10-band Equalizer with presets (Flat, Bass Boost, Treble Boost, Vocal, Rock, Electronic, Classical, Pop, Acoustic)
- Crossfade, Gapless playback, Playback speed control, Skip silence
- Extension system with QuickJS sandbox (Revera/Mornye compatible)
- Mornye sidecar process manager (auto-download binary)
- Modern UI with Tailwind CSS (Dark/Light/System themes)
- Custom title bar with window controls
- Sidebar navigation with playlist grouping by source
- Home view with recently played, made for you, playlists
- Search view with unified Spotify + YouTube Music results
- Library view with grid/list modes
- Playlist view with track table
- Settings view (Accounts, Downloads, Playback, Appearance, Advanced)
- Player bar with queue, volume, repeat, shuffle
- Persistent settings with Zustand stores

### Security
- Spotify tokens stored securely in SQLite
- YouTube Music cookies encrypted (base64 + planned proper encryption)
- CSP configured for Tauri WebView

---

## [0.1.0] - 2026-11-28

### Added
- Initial release
- Core architecture implemented
- All major features functional

---

## Release Process

### Creating a Release

1. Update version in `package.json` and `src-tauri/Cargo.toml`
2. Update CHANGELOG.md
3. Create and push tag:

```bash
# From revera-player directory
git add .
git commit -m "chore: release v0.1.0"
git tag v0.1.0
git push origin main --tags
```

3. GitHub Actions will:
   - Build for x64 (MSVC)
   - Create MSI + NSIS installers + portable EXE
   - Upload as artifacts
   - Create GitHub Release with assets

### Downloading Artifacts

**From Actions tab:**
1. Go to Actions → Latest workflow run
2. Download `revera-player-x86_64-pc-windows-msvc` artifact

**From Releases page:**
1. Go to Releases → Latest
3. Download:
   - `Revera-Player-v0.1.0-x86_64-pc-windows-msvc.msi` (installer)
   - `Revera-Player-v0.1.0-x86_64-pc-windows-msvc-setup.exe` (NSIS installer)
   - `revera-player-x86_64-pc-windows-msvc.exe` (portable)

### Manual Build (if needed)

```bash
# Local build
cd revera-player
npm install
npm run tauri build
```

Output in `src-tauri/target/release/bundle/`