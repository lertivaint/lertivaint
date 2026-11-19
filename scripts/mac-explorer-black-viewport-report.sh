#!/usr/bin/env bash
# Siyah viewport — terminal özeti: dalga, renderer smoke, LVOS shm, CEF teşhis.
# Kullanım: bash scripts/mac-explorer-black-viewport-report.sh [APP]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

echo "=== mac-explorer-black-viewport-report ==="
echo "app: ${APP}"
echo "repo wave: $(grep -m1 'EXPLORER_SHELL_FIX_WAVE' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" | sed 's/.*"\([^"]*\)".*/\1/')"
echo ""

if [[ -d "${APP}" ]]; then
  echo "--- kurulu şerit ---"
  UI="${APP}/Contents/Resources/_up_/ui/index.html"
  if [[ -f "${UI}" ]]; then
    grep -o 'main.js?v=[^"]*' "${UI}" | head -1 || true
  else
    find "${APP}/Contents/Resources" -name 'index.html' -print -quit 2>/dev/null | while read -r f; do
      grep -o 'main.js?v=[^"]*' "${f}" | head -1
    done
  fi
  strings "${APP}/Contents/MacOS/"* 2>/dev/null | grep -E '0\.0\.33-osr-' | sort -u | head -3 || true
  echo ""
fi

DIAG_DIR="${TMPDIR:-/tmp}/lertivaint-black-viewport-$$"
mkdir -p "${DIAG_DIR}"

for URL in "https://example.com/" "https://www.google.com/"; do
  echo "=== smoke + IPC parse: ${URL} ==="
  SMOKE_LOG="${DIAG_DIR}/smoke-$(echo "${URL}" | tr '/:' '__').log"
  set +e
  bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "${URL}" >"${SMOKE_LOG}" 2>&1
  RC=$?
  set -e
  tail -n 6 "${SMOKE_LOG}" || true
  node "${ROOT}/scripts/mac-explorer-osr-ipc-parse.mjs" "${SMOKE_LOG}" || true
  shm="$(grep -o '"osr_full_shm_path":"[^"]*"' "${SMOKE_LOG}" 2>/dev/null | head -1 | sed 's/.*"osr_full_shm_path":"//;s/"$//' || true)"
  if [[ -n "${shm}" && -f "${shm}" ]]; then
    bash "${ROOT}/scripts/mac-explorer-live-osr-probe.sh" "${APP}" "${URL}" 2>&1 | tail -n 12 || true
  fi
  echo "smoke rc=${RC}"
  echo ""
done

echo "=== CEF navigate diagnose (example.com) ==="
bash "${ROOT}/scripts/mac-explorer-cef-navigate-diagnose.sh" "${APP}" "https://example.com/" 2>&1 | tail -n 25 || true
echo ""
echo "diag logs: ${DIAG_DIR}"
echo ""
echo "=== Canlı Explorer (siyah ekran anında) ==="
echo "1) LERTIVAINT_EXPLORER_TRACE=1 bash scripts/mac-explorer-launch-trace.sh"
echo "2) Omnibox → https://www.google.com/"
echo "3) Web Inspector:"
echo "   await window.__TAURI__.core.invoke('shell_osr_live_report')"
echo "   await window.__TAURI__.core.invoke('shell_active_osr_shm_probe')"
echo "Beklenen şerit: 0.0.33-osr-tauri-shm (main.js?v=…)"
echo "   await window.__TAURI__.core.invoke('shell_fetch_active_osr_display', { maxWidth: 960, maxHeight: 540 })"
echo "Tam rapor bu dosyayı PR/issue'ya yapıştırın."