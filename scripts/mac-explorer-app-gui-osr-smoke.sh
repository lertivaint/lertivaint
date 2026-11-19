#!/usr/bin/env bash
# Gerçek .app GUI: LERTIVAINT_EXPLORER_OSR_GUI_SMOKE ile example.com OSR + HUD zinciri.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
TIMEOUT_SEC="${LERTIVAINT_GUI_SMOKE_TIMEOUT_SEC:-120}"
RESULT="${HOME}/Library/Application Support/lertivaint/explorer-osr-smoke-result.json"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

BIN="${APP}/Contents/MacOS/explorer-desktop"
if [[ ! -x "${BIN}" ]]; then
  echo "HATA: ${BIN} yok"
  exit 2
fi

echo "=== mac-explorer-app-gui-osr-smoke ==="
echo "smoke_contract: v40-osr-parity-p100-wave3 (main)"
echo "app: ${APP}"
echo "timeout: ${TIMEOUT_SEC}s"

rm -f "${RESULT}"

export LERTIVAINT_EXPLORER_OSR_GUI_SMOKE=1
export LERTIVAINT_EXPLORER_TRACE=1

"${BIN}" >/tmp/lertivaint-gui-osr-smoke.log 2>&1 &
PID=$!
cleanup() {
  kill "${PID}" 2>/dev/null || true
}
trap cleanup EXIT

deadline=$((SECONDS + TIMEOUT_SEC))
while [[ "${SECONDS}" -lt "${deadline}" ]]; do
  if ! kill -0 "${PID}" 2>/dev/null; then
    if [[ -f "${RESULT}" ]] && command -v jq >/dev/null 2>&1; then
      if jq -e '.ok == true' "${RESULT}" >/dev/null 2>&1; then
        echo "OK: GUI OSR smoke result"
        jq '{ok,chain_one_to_one,hud_chain_ready,surface_visible,frame_width,shm_width}' "${RESULT}"
        trap - EXIT
        exit 0
      fi
    fi
    echo "HATA: uygulama kapandı ama smoke ok değil"
    tail -20 /tmp/lertivaint-gui-osr-smoke.log || true
    exit 10
  fi
  if [[ -f "${RESULT}" ]] && command -v jq >/dev/null 2>&1; then
    if jq -e '.ok == true' "${RESULT}" >/dev/null 2>&1; then
      echo "OK: GUI OSR smoke (HUD chain)"
      jq '{ok,chain_one_to_one,hud_chain_ready,surface_visible}' "${RESULT}"
      kill "${PID}" 2>/dev/null || true
      trap - EXIT
      exit 0
    fi
  fi
  sleep 2
done

echo "HATA: GUI smoke zaman aşımı (${TIMEOUT_SEC}s)"
tail -30 /tmp/lertivaint-gui-osr-smoke.log || true
[[ -f "${RESULT}" ]] && cat "${RESULT}" || echo "(result yok)"
exit 11