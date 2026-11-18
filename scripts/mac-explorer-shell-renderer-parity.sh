#!/usr/bin/env bash
# Kabuk (Tauri) ile aynı spawn hedefi — Renderer.app Mach-O + bundled-renderer-smoke env parity.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
URL="${2:-https://example.com/}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

echo "=== mac-explorer-shell-renderer-parity ==="
echo "app: ${APP}"
echo "url: ${URL}"
echo "not: smoke doğrudan CEF exec kullanır; kabuk resolve_renderer_bin → Renderer.app olmalı"

if [[ ! -f "${RES}/cef-bundle-manifest.json" ]]; then
  echo "HATA: CEF stage yok"
  exit 2
fi

exec bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "${URL}"