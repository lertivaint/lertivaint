#!/usr/bin/env bash
# Renderer smoke + compositor env preset (Faz 14 — terminal teşhis).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
URL="${2:-https://example.com/}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

WAVE="$(grep -m1 'EXPLORER_SHELL_FIX_WAVE' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" \
  | sed -n 's/.*= "\([^"]*\)".*/\1/p')"
echo "=== mac-explorer-compositor-attach-report ==="
echo "repo_shell_wave: ${WAVE:-unknown}"
echo "app: ${APP}"
echo "url: ${URL}"
echo "not: canlı attach-wired yalnız Explorer .app içinde (data-osr-compositor-attach-wired)"

export LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE=1
bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "${URL}"