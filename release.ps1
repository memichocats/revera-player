<#
.SYNOPSIS
    Create a new release tag and push to GitHub (triggers CI build)

.DESCRIPTION
    This script updates version numbers, creates a git tag, and pushes to origin.
    GitHub Actions will automatically build Windows installers and create a release.

.PARAMETER Version
    Version string (e.g., "1.0.0", "1.0.0-beta.1", "1.0.0-rc.1")

.PARAMETER Message
    Release commit message (default: "chore: release v{Version}")

.EXAMPLE
    .\release.ps1 1.0.0
    .\release.ps1 1.0.0-beta.1 -Message "feat: add new feature"
#>

param(
    [Parameter(Mandatory=$true, Position=0)]
    [string]$Version,

    [Parameter(Mandatory=$false)]
    [string]$Message = "chore: release v$Version"
)

# Validate version format
if (-not $Version -match '^\d+\.\d+\.\d+(-(alpha|beta|rc)\.\d+)?$') {
    Write-Error "Version must be semver format: X.Y.Z or X.Y.Z-(alpha|beta|rc).N"
    exit 1
}

$tag = "v$Version"
$projectDir = "revera-player"

Write-Host "🚀 Preparing release $tag..." -ForegroundColor Cyan

# Check we're in a git repo
if (-not (Test-Path ".git")) {
    Write-Error "Not in a git repository. Run from repo root."
    exit 1
}

# Check for uncommitted changes
$status = git status --porcelain
if ($status) {
    Write-Warning "Uncommitted changes detected:"
    git status --short
    $confirm = Read-Host "Continue anyway? (y/N)"
    if ($confirm -notmatch '^y') { exit 1 }
}

# Update package.json version
$packagePath = Join-Path $projectDir "package.json"
$package = Get-Content $packagePath -Raw | ConvertFrom-Json
$package.version = $Version
$package | ConvertTo-Json -Depth 10 | Set-Content $packagePath
Write-Host "✅ Updated $packagePath to $Version"

# Update Cargo.toml version
$cargoPath = Join-Path $projectDir "src-tauri" "Cargo.toml"
$cargoContent = Get-Content $cargoPath -Raw
$cargoContent = $cargoContent -replace '(?m)^version\s*=\s*".*"$', "version = `"$Version`""
Set-Content $cargoPath -Value $cargoContent
Write-Host "✅ Updated $cargoPath to $Version"

# Update tauri.conf.json version
$tauriConfPath = Join-Path $projectDir "src-tauri" "tauri.conf.json"
$tauriConf = Get-Content $tauriConfPath -Raw | ConvertFrom-Json
$tauriConf.version = $Version
$tauriConf | ConvertTo-Json -Depth 10 | Set-Content $tauriConfPath
Write-Host "✅ Updated $tauriConfPath to $Version"

# Git commit and tag
Write-Host "📝 Committing changes..."
git add $packagePath $cargoPath $tauriConfPath
git commit -m $Message

Write-Host "🏷️  Creating tag $tag..."
git tag -a $tag -m "Release $tag"

Write-Host "📤 Pushing to origin..."
git push origin main
git push origin $tag

Write-Host ""
Write-Host "✅ Release $tag created and pushed!" -ForegroundColor Green
Write-Host ""
Write-Host "Next steps:"
Write-Host "  1. Go to GitHub Actions tab to watch the build"
Write-Host "  2. Once complete, check Releases page for installers"
Write-Host "  3. Artifacts available for 30 days in Actions"
Write-Host ""
Write-Host "Direct links:"
Write-Host "  Actions: https://github.com/$(git config --get remote.origin.url | sed 's/.*github.com[:/]\(.*\)\.git/\1/')/actions"
Write-Host "  Releases: https://github.com/$(git config --get remote.origin.url | sed 's/.*github.com[:/]\(.*\)\.git/\1/')/releases"