#!/usr/bin/env bash
# P0 günlük kapı: repo ship-lock sabitleri + Applications günlük sürücü smoke + Intel paste.
# Tam scripts/cpf0-ship-lock-verify.sh yalnızca CI/release içindir (CPF-0…12 program zinciri).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

node "${ROOT}/scripts/verify-cpf0-ship-lock.mjs"

if [[ "$(uname -s)" == "Darwin" && -d "${APP}" ]]; then
  export LERTIVAINT_GOLDEN_URL_LIMIT="${LERTIVAINT_GOLDEN_URL_LIMIT:-3}"
  bash "${ROOT}/scripts/mac-explorer-shell-daily-driver-smoke.sh" "${APP}"
else
  echo "[intel-daily-ship-gate] skip .app smoke (Darwin .app yok: ${APP})"
fi

bash "${ROOT}/scripts/mac-explorer-intel-paste-report.sh"