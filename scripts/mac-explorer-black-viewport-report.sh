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
echo "repo wave: $(grep -A1 'pub(crate) const EXPLORER_SHELL_FIX_WAVE' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" | tail -1 | sed -n 's/.*"\([^"]*\)".*/\1/p')"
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
echo "=== Canlı Explorer (omnibox sonrası terminal) ==="
echo "1) Omnibox → https://www.google.com/ (veya example.com)"
echo "2) bash scripts/mac-explorer-read-osr-nav-diag.sh"
echo "3) Tam özet: bash scripts/mac-explorer-full-terminal-diagnose.sh"
echo "4) Trace: LERTIVAINT_EXPLORER_TRACE=1 bash scripts/mac-explorer-launch-trace.sh"
echo "Beklenen şerit: EXPLORER_SHELL_FIX_WAVE (lib.rs) + main.js?v=… (ör. 0.0.176-mac-osr-holistic-wave-p23-7ba5)"
echo "Nav diag: bash scripts/mac-explorer-read-osr-nav-diag.sh (operator_hint alanı)"
echo "Canlı meta (Inspector opsiyonel): shell_osr_live_report / shell_active_osr_shm_probe"
echo "Tam rapor bu çıktıyı PR/issue'ya yapıştırın."