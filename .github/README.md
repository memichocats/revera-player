# GitHub Actions Workflows

## Build Windows EXE (`.github/workflows/build.yml`)

Automatically builds Windows installers on every tag push.

### Triggers
- **Tag push**: `git push origin v1.0.0` → builds + creates GitHub Release
- **Manual**: Actions tab → "Run workflow" → enter version

### Outputs
| Artifact | Description |
|----------|-------------|
| `Revera-Player-vX.Y.Z-x86_64-pc-windows-msvc.msi` | Windows Installer (recommended) |
| `Revera-Player-vX.Y.Z-x86_64-pc-windows-msvc-setup.exe` | NSIS Installer |
| `revera-player-x86_64-pc-windows-msvc.exe` | Portable standalone |

### Creating a Release

```bash
# Using the release script (recommended)
cd revera-player
.\release.ps1 1.0.0

# Or manually
git tag v1.0.0
git push origin v1.0.0
```

### Build Matrix
Currently builds **x64 (MSVC)** only. ARM64 commented out (enable when GitHub provides ARM64 Windows runners).

### Artifacts Retention
- **Actions artifacts**: 30 days
- **GitHub Release assets**: Permanent

### Manual Build (if CI fails)

```bash
# On Windows with tools installed
cd revera-player
npm install
npm run tauri build
```

Output: `src-tauri/target/release/bundle/`

### Troubleshooting

| Issue | Solution |
|-------|----------|
| Build timeout | Increase `timeout-minutes` in workflow |
| Rust compile error | Check `RUST_BACKTRACE=1` in logs |
| Frontend build fail | Verify `npm ci` and `npm run build` locally |
| Signing error | Windows builds don't require code signing by default |

### Secrets (if needed later)
| Secret | Purpose |
|--------|---------|
| `CODE_SIGN_CERT` | Windows code signing certificate (base64) |
| `CODE_SIGN_PASSWORD` | Certificate password |
| `APPLE_ID` / `APPLE_TEAM_ID` | macOS notarization (future) |