#!/usr/bin/env bash
# Tek seferlik Mac worker hazırlığı (Cursor self-hosted + vitrin publish).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-worker-setup] macOS gerekli"
  exit 1
fi

if ! xcode-select -p &>/dev/null; then
  echo "[mac-worker-setup] Xcode Command Line Tools yok — kurulum penceresi açılacak"
  xcode-select --install || true
  echo "  Kurulum bitince scripti tekrar çalıştırın."
  exit 1
fi

if ! command -v rustc &>/dev/null; then
  echo "[mac-worker-setup] rustup kuruluyor…"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

if ! command -v agent &>/dev/null; then
  echo "[mac-worker-setup] Cursor CLI yok:"
  echo "  curl https://cursor.com/install -fsS | bash"
  echo "  agent login"
  exit 1
fi

echo "[mac-worker-setup] explorer-desktop release denemesi (uzun sürebilir)…"
cargo build --release -p explorer-desktop

node scripts/verify-vitrin-macos-pipeline.mjs

echo ""
echo "[mac-worker-setup] ok — sonraki adımlar: docs/MAC_WORKER_SETUP.md"
echo "  agent worker start --name lertiva-mac --worker-dir \"$ROOT\""