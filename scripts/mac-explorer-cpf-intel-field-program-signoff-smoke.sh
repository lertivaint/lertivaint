#!/usr/bin/env bash
# CPF-3…12 Intel + CPF-PROGRAM-R-7 — tek operatör repo kapısı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf-intel-field-program-signoff-smoke ==="
echo "contract: cpf-intel-field-program-signoff-v1 (consumer surface → CPF-12 Intel → PROGRAM-R-7)"

node "${ROOT}/scripts/verify-cpf-intel-field-program-signoff.mjs"
node "${ROOT}/scripts/verify-mac-osr-intel-field-bridge.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: ship-lock Mac smokes (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

echo "operatör: Intel zincir tamam — isteğe bağlı tam ship: bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""
echo "OK: CPF Intel field program signoff (repo)"