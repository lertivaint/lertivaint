#!/usr/bin/env bash
# CPF-9 SP-5 — strict sync/PWA üretim kapısı saha kaydı (macOS .app isteğe bağlı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf9-sync-production-gate-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf9-production-gate-field-last.json"

echo "=== mac-explorer-cpf9-production-gate-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
# SP-5 tam strict yolu: CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL=1 (LERTIVAINT_SYNC_PWA_STRICT=1 saha)

PROBE_JSON="$(
  CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL="${CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL:-}" \
    node "${ROOT}/scripts/mac-explorer-cpf9-production-gate-field-probe.mjs"
)"

node "${ROOT}/scripts/cpf9-sync-sp5-production-gate-field-mock-smoke.mjs"
SMOKE_OK=$?

APP_PRESENT=0
APP_PATH=""
if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  APP_PRESENT=1
  APP_PATH="${APP}"
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP_PATH}" APP_PRESENT="${APP_PRESENT}" \
  PROBE_JSON="${PROBE_JSON}" SMOKE_OK="${SMOKE_OK}" RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const probe = JSON.parse(process.env.PROBE_JSON);
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH || null,
    app_present: process.env.APP_PRESENT === '1',
    strict_env_var: probe.strict_env_var,
    production_gate_test: probe.production_gate_test,
    ipc_command: probe.ipc_command,
    production_gate_field_full: probe.production_gate_field_full === true,
    strict_env_required_for_full: probe.strict_env_required_for_full === true,
    gate_smoke_exit: Number(process.env.SMOKE_OK),
    gate_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: cpf9 sync production gate mock smoke başarısız"
  exit 1
fi

echo "OK: CPF-9 SP-5 production gate field"