#!/usr/bin/env bash
# GUI/Hz gerekmez — Explorer kapalıyken iki JSON yazar.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[export-operator-parity-json] yalnızca macOS"
  exit 1
fi

APP="${1:-/Applications/Lertivaint Explorer.app}"
BIN="${APP}/Contents/MacOS/explorer-desktop"
if [[ ! -x "${BIN}" ]]; then
  APP="${ROOT}/pack/Lertivaint Explorer.app"
  BIN="${APP}/Contents/MacOS/explorer-desktop"
fi
if [[ ! -x "${BIN}" ]]; then
  echo "HATA: explorer-desktop binary yok"
  exit 2
fi

if pgrep -qx "explorer-desktop" 2>/dev/null || pgrep -fl "Lertivaint Explorer" 2>/dev/null | grep -q .; then
  echo "UYARI: Explorer açık — önce ⌘Q ile kapatın (shell state kilidi)"
  echo "  osascript -e 'quit app \"Lertivaint Explorer\"' 2>/dev/null || true"
fi

echo "=== mac-explorer-export-operator-parity-json ==="
echo "bin: ${BIN}"
"${BIN}" --export-operator-parity-json

SUPPORT="${HOME}/Library/Application Support/lertivaint"
echo ""
for f in "${SUPPORT}/explorer-developer-cursor-bundle-last.json" "${SUPPORT}/cpf8-devtools-status-last.json"; do
  stat -f "%Sm %z bytes %N" -t "%Y-%m-%d %H:%M:%S" "${f}"
  jq '{app: .app_version, wave: (.shell_fix_wave // .contract), pct: .field_completeness_percent}' "${f}" 2>/dev/null || true
done