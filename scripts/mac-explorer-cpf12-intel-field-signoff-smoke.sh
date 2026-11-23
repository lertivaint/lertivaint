#!/usr/bin/env bash
# CPF-12 Intel daily driver — mobil program zinciri + B12 ship gate (CPF-1…12 kapanış).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf12-intel-field-signoff-smoke ==="
echo "contract: cpf12-intel-field-signoff-v1 (CPF-11 → CPF-12)"

node "${ROOT}/scripts/verify-cpf12-intel-field-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac mobil extras (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/run-mobile-product-smoke.sh"

echo "operatör: shell_mobile_parity_status → cpf12-ship fixture"
echo "operatör: Android/iOS static gate → mobile-ship-gate workflow"
echo "OK: CPF-12 Intel field signoff (repo + B12 mobile smoke)"