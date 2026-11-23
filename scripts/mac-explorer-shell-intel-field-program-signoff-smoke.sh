#!/usr/bin/env bash
# CPF Intel + kabuk program stack — tek operatör repo kapısı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-shell-intel-field-program-signoff-smoke ==="
echo "contract: shell-intel-field-program-signoff-v1 (CPF Intel saha → kabuk C2→B2)"

node "${ROOT}/scripts/verify-shell-intel-field-program-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: ship-lock Mac smokes (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

echo "operatör: Shell Intel program tamam — tam ship: bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""
echo "OK: Shell Intel field program signoff (repo)"