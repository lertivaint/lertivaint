#!/usr/bin/env bash
# DMG yayın sonrası OSR e2e smoke (Big Sur Intel / Apple Silicon matris).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-vitrin-publish-and-osr-smoke ==="

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

bash "${ROOT}/scripts/mac-vitrin-publish-cef-auto.sh"
export LERTIVAINT_SKIP_GUI_SMOKE="${LERTIVAINT_SKIP_GUI_SMOKE:-0}"
bash "${ROOT}/scripts/mac-explorer-app-osr-e2e-smoke.sh" "${APP}"