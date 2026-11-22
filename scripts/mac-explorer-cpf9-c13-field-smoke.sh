#!/usr/bin/env bash
# CPF-9 SP-4 — C13 competitor bundle saha kaydı (macOS .app isteğe bağlı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf9-sync-c13-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf9-c13-field-last.json"

echo "=== mac-explorer-cpf9-c13-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
# SP-4 tam bundle: CPF9_C13_FIELD_COMPETITOR_FULL=1 (opsiyonel)

PROBE_JSON="$(
  CPF9_C13_FIELD_COMPETITOR_FULL="${CPF9_C13_FIELD_COMPETITOR_FULL:-}" \
    node "${ROOT}/scripts/mac-explorer-cpf9-c13-field-probe.mjs"
)"

node "${ROOT}/scripts/verify-c13-sync-competitor.mjs"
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
    competitor_doc: probe.competitor_doc,
    c13_verify_script: probe.c13_verify_script,
    pf13_finish_script: probe.pf13_finish_script,
    rust_gate_test: probe.rust_gate_test,
    c13_competitor_field_full: probe.c13_competitor_field_full === true,
    c13_smoke_exit: Number(process.env.SMOKE_OK),
    c13_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: verify-c13-sync-competitor başarısız"
  exit 1
fi

echo "OK: CPF-9 SP-4 C13 field (competitor bundle)"