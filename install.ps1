$ErrorActionPreference = 'Stop'

$Repo = "phcodesage/sagemovies-tui"
$BinaryName = "sagemovies-tui"

Write-Host "========================================================" -ForegroundColor Cyan
Write-Host "   🎬 Installing SageMovies TUI ($BinaryName)..." -ForegroundColor Cyan
Write-Host "========================================================" -ForegroundColor Cyan

if (Get-Command cargo -ErrorAction SilentlyContinue) {
    Write-Host "📦 Building and installing via Cargo..." -ForegroundColor Yellow
    cargo install --git "https://github.com/$Repo.git" --force
    Write-Host ""
    Write-Host "✅ Installation complete!" -ForegroundColor Green
    Write-Host "🚀 Run '$BinaryName' in your terminal to start streaming!" -ForegroundColor Green
    exit 0
}

Write-Host "❌ Rust/Cargo was not found. Please install Rust from https://rustup.rs" -ForegroundColor Red
