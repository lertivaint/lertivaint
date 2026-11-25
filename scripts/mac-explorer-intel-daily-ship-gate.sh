#!/usr/bin/env bash
# P0 günlük kapı: Applications dmg ship-lock + Intel paste (yeni build sonrası bir kez).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
bash "${ROOT}/scripts/cpf0-ship-lock-verify.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-intel-paste-report.sh"