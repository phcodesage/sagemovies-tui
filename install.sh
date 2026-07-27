#!/usr/bin/env bash
set -e

REPO="phcodesage/sagemovies-tui"
BINARY_NAME="sagemovies-tui"
ALIAS_NAME="moviebox-tui"
INSTALL_DIR="${HOME}/.local/bin"

echo "========================================================"
echo "   🎬 Installing SageMovies TUI / MovieBox TUI..."
echo "========================================================"

mkdir -p "${INSTALL_DIR}"

if command -v cargo >/dev/null 2>&1; then
    echo "📦 Building and installing binary via Cargo..."
    cargo install --git "https://github.com/${REPO}.git" --force
    echo ""
    echo "✅ Installation complete!"
    echo "🚀 Run 'sagemovies-tui' or 'moviebox-tui' in your terminal to start streaming!"
    exit 0
fi

echo "❌ Cargo/Rust is not found in your PATH."
echo "   Please install Rust from https://rustup.rs and re-run this script."
exit 1
