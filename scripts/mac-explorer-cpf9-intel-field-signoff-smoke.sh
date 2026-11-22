#!/usr/bin/env bash
# CPF-9 Intel daily driver — Sync/PWA program zinciri.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf9-intel-field-signoff-smoke ==="
echo "contract: cpf9-sync-pwa-v1 + cpf9r7-program-signoff-v1"

node "${ROOT}/scripts/verify-cpf9-sync-pwa.mjs"
node "${ROOT}/scripts/verify-cpf9r7-program-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac Sync/PWA field (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/mac-explorer-cpf9-b13-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf9-pwa-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf9-c13-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf9-production-gate-field-smoke.sh" "${APP}"

echo "operatör: shell_export_sync_pwa_parity_status_json → cpf9-sync-status-last.json"
echo "operatör: bash scripts/mac-explorer-cpf9-sync-field-100-signoff.sh (SP-6)"
echo "OK: CPF-9 Intel field signoff (repo verify + SP-2..5)"