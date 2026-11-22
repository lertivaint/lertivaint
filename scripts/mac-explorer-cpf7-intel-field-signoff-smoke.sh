#!/usr/bin/env bash
# CPF-7 Intel daily driver — extensions program zinciri + Mac field smokes.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf7-intel-field-signoff-smoke ==="
echo "contract: cpf7-extensions-v1 + cpf7-extensions-r6-program-v1"

node "${ROOT}/scripts/verify-cpf7-extensions.mjs"
node "${ROOT}/scripts/verify-cpf7r7-program-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac extensions field (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/mac-explorer-cpf7-runtime-host-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf7-sideload-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf7-golden-green-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf7-extensions-program-r6-signoff.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf7-extensions-field-100-signoff.sh" "${APP}"

echo "operatör: shell_export_extensions_parity_status_json → cpf7-extensions-status-last.json"
echo "operatör: cpf7-extensions-program-signoff-last.json — R6 program kapanış"
echo "operatör: cpf7-extensions-field-100-signoff-last.json — EX-6 saha %100 signoff"
echo "OK: CPF-7 Intel field signoff (repo + field smokes)"