#!/usr/bin/env bash
# CPF-8 Intel daily driver — DevTools program zinciri + Mac field smokes.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf8-intel-field-signoff-smoke ==="
echo "contract: cpf8-intel-field-signoff-v1 (CPF-7 → CPF-8)"

node "${ROOT}/scripts/verify-cpf8-intel-field-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac DevTools field (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/mac-explorer-cpf8-b11-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf8-e11-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf8-c11-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf8-production-gate-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf8-devtools-program-r6-signoff.sh" "${APP}"
if [[ "${CPF8_SKIP_NESTED_FIELD_100_SIGNOFF:-0}" != "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-signoff.sh" "${APP}"
fi

echo "operatör: shell_export_devtools_parity_status_json → cpf8-devtools-status-last.json"
echo "operatör: cpf8-devtools-program-signoff-last.json — R6 program kapanış"
echo "operatör: cpf8-devtools-field-100-signoff-last.json — DT-6 saha %100 signoff"
echo "OK: CPF-8 Intel field signoff (repo + field smokes)"