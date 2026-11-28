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

bash "${ROOT}/scripts/mac-explorer-intel-paste-report.sh"