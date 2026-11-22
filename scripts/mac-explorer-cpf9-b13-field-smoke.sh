#!/usr/bin/env bash
# CPF-9 SP-2 — B13 iki cihaz round-trip saha kaydı (macOS .app isteğe bağlı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf9-sync-b13-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf9-b13-field-last.json"

echo "=== mac-explorer-cpf9-b13-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
# SP-2 tam round-trip: CPF9_B13_FIELD_ROUNDTRIP_FULL=1 (opsiyonel)

PROBE_JSON="$(
  CPF9_B13_FIELD_ROUNDTRIP_FULL="${CPF9_B13_FIELD_ROUNDTRIP_FULL:-}" \
    node "${ROOT}/scripts/mac-explorer-cpf9-b13-field-probe.mjs"
)"

node "${ROOT}/scripts/verify-b13-sync-mvp.mjs"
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
    roundtrip_profile_a: probe.roundtrip_profile_a,
    roundtrip_profile_b: probe.roundtrip_profile_b,
    expected_imported: probe.expected_imported,
    expected_on_b: probe.expected_on_b,
    b13_roundtrip_field_full: probe.b13_roundtrip_field_full === true,
    b13_smoke_exit: Number(process.env.SMOKE_OK),
    b13_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: verify-b13-sync-mvp başarısız"
  exit 1
fi

echo "OK: CPF-9 SP-2 B13 field round-trip"