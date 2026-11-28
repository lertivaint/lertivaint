#!/usr/bin/env bash
# P0 günlük kapı: repo ship-lock sabitleri + Applications günlük sürücü smoke + Intel paste.
# Tam scripts/cpf0-ship-lock-verify.sh yalnızca CI/release içindir (CPF-0…12 program zinciri).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

node "${ROOT}/scripts/verify-cpf0-ship-lock.mjs"
node "${ROOT}/scripts/verify-mac-osr-intel-field-bridge.mjs"
node "${ROOT}/scripts/verify-mac-osr-intel-paste-program-bridge.mjs"
node "${ROOT}/scripts/verify-mac-osr-program-signoff-chain.mjs"
node "${ROOT}/scripts/verify-mac-osr-holistic-program-complete.mjs"
node "${ROOT}/scripts/verify-mac-osr-deferred-plan-queue.mjs"
node "${ROOT}/scripts/verify-mac-osr-renderer-mutex-scope.mjs"
node "${ROOT}/scripts/verify-mac-explorer-gui-osr-e2e-ci.mjs"
node "${ROOT}/scripts/verify-mac-osr-nav-ipc-recovery.mjs"
node "${ROOT}/scripts/verify-mac-osr-daily-driver-holistic-wave.mjs"

if [[ "$(uname -s)" == "Darwin" && -d "${APP}" ]]; then
  export LERTIVAINT_GOLDEN_URL_LIMIT="${LERTIVAINT_GOLDEN_URL_LIMIT:-3}"
  bash "${ROOT}/scripts/mac-explorer-shell-daily-driver-smoke.sh" "${APP}"
else
  echo "[intel-daily-ship-gate] skip .app smoke (Darwin .app yok: ${APP})"
fi

# P4 OSR tab sync: varsayılan yumuşak (sync json yoksa geç); LERTIVAINT_OSR_TAB_SIGNOFF_STRICT=1 ile kapı.
if [[ "${LERTIVAINT_OSR_TAB_SIGNOFF_STRICT:-0}" == "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-tab-field-signoff.sh" "${APP}"
else
  bash "${ROOT}/scripts/mac-explorer-osr-tab-field-signoff.sh" "${APP}" || true
fi

if [[ "${LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT:-0}" == "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-strict-three-layer-gate.sh" "${APP}"
else
  STAMP="${HOME}/Library/Application Support/lertivaint/mac-osr-three-layer-program-signoff.ok"
  if [[ -f "${STAMP}" ]]; then
    echo "[intel-daily-ship-gate] P21 stamp present (soft OK)"
  else
    echo "[intel-daily-ship-gate] P21 stamp yok — holistik saha: mac-explorer-osr-holistic-program-complete.sh --mac-field"
  fi
fi

bash "${ROOT}/scripts/mac-explorer-intel-paste-report.sh"