#!/usr/bin/env bash
# Siyah viewport / CEF canlı — tüm terminal çıktısı (smoke + shm + son navigate + crash).
# Kullanım: bash scripts/mac-explorer-full-terminal-diagnose.sh [APP]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

echo "=== mac-explorer-full-terminal-diagnose ==="
echo "app: ${APP}"
echo "repo wave: $(grep -A1 'pub(crate) const EXPLORER_SHELL_FIX_WAVE' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" | tail -1 | sed -n 's/.*"\([^"]*\)".*/\1/p')"
echo ""

echo "--- 1) black-viewport-report ---"
bash "${ROOT}/scripts/mac-explorer-black-viewport-report.sh" "${APP}" || true
echo ""

echo "--- 2) son canlı navigate diag ---"
bash "${ROOT}/scripts/mac-explorer-read-osr-nav-diag.sh" || true
echo ""

echo "--- 2b) OSR tıklama / input diag (bir kez canvas’a tıkladıktan sonra anlamlı) ---"
bash "${ROOT}/scripts/mac-explorer-osr-input-diagnose.sh" "${APP}" || true
echo ""

echo "--- 3) renderer crash (son 48s) ---"
CRASH_DIR="${HOME}/Library/Logs/DiagnosticReports"
if [[ -d "${CRASH_DIR}" ]]; then
  ls -t "${CRASH_DIR}"/*Explorer* "${CRASH_DIR}"/*Lertivaint* "${CRASH_DIR}"/*cef* 2>/dev/null | head -5 | while read -r f; do
    echo "crash: ${f}"
    grep -E 'Exception|Termination|Process:' "${f}" 2>/dev/null | head -8 || true
  done
else
  echo "DiagnosticReports yok"
fi
echo ""

echo "--- 4) kurulu renderer yolları ---"
if [[ -d "${APP}" ]]; then
  STAGE="${APP}/Contents/Resources/macos-beta-cef-resources"
  for p in \
    "${STAGE}/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer" \
    "${STAGE}/bin/explorer-renderer" \
    "${STAGE}/bin/explorer-renderer-bin"; do
    if [[ -f "${p}" ]]; then
      echo "ok: ${p}"
    fi
  done
fi
echo ""
echo "Canlı siyah ekran: Explorer açık → omnibox navigate → tekrar:"
echo "  bash scripts/mac-explorer-read-osr-nav-diag.sh"
echo "Trace: LERTIVAINT_EXPLORER_TRACE=1 bash scripts/mac-explorer-launch-trace.sh"