#!/usr/bin/env bash
# GUI/Hz gerekmez — Explorer kapalıyken parity JSON yazar.
# CPF-5 %100: LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT=1 — mac-explorer-cpf5-sandbox-field-100-terminal.sh
# CPF-8 %100: LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT=1 — mac-explorer-cpf8-devtools-field-100-terminal.sh
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[export-operator-parity-json] yalnızca macOS"
  exit 1
fi

APP="${1:-/Applications/Lertivaint Explorer.app}"
BIN="${EXPLORER_DESKTOP_BIN:-}"
if [[ -n "${BIN}" && "${BIN}" == ~* ]]; then
  BIN="${HOME}${BIN#\~}"
fi
if [[ -z "${BIN}" ]] || [[ ! -x "${BIN}" ]]; then
  BIN="${APP}/Contents/MacOS/explorer-desktop"
fi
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
for f in \
  "${SUPPORT}/cpf3-fluidity-status-last.json" \
  "${SUPPORT}/cpf5-sandbox-status-last.json" \
  "${SUPPORT}/cpf6-web-compat-status-last.json" \
  "${SUPPORT}/cpf7-extensions-status-last.json" \
  "${SUPPORT}/cpf8-devtools-status-last.json" \
  "${SUPPORT}/cpf9-sync-status-last.json" \
  "${SUPPORT}/explorer-developer-cursor-bundle-last.json"; do
  if [[ -f "${f}" ]]; then
    stat -f "%Sm %z bytes %N" -t "%Y-%m-%d %H:%M:%S" "${f}"
    jq '{pct: .field_completeness_percent, tier: .field_tier}' "${f}" 2>/dev/null || true
  else
    echo "eksik: ${f}"
  fi
done
echo ""
echo "Parity holistic: bash scripts/mac-explorer-parity-holistic-test.sh"