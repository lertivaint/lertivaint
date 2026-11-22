#!/usr/bin/env bash
# CPF-8 program R3 — E11 program tabanı + inspect fixture saha kaydı (macOS .app isteğe bağlı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf8-devtools-r3-e11-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf8-e11-field-last.json"

echo "=== mac-explorer-cpf8-e11-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
# DT-3 tam fixture: CPF8_E11_FIELD_INSPECT_FULL=1 (opsiyonel)

PROBE_JSON="$(
  CPF8_E11_FIELD_INSPECT_FULL="${CPF8_E11_FIELD_INSPECT_FULL:-}" \
    node "${ROOT}/scripts/mac-explorer-cpf8-e11-field-probe.mjs"
)"
INSPECT_URL="$(node -e "console.log(JSON.parse(process.argv[1]).inspect_fixture_url)" "${PROBE_JSON}")"
INSPECT_SEL="$(node -e "console.log(JSON.parse(process.argv[1]).inspect_fixture_selector)" "${PROBE_JSON}")"
INSPECT_TITLE="$(node -e "console.log(JSON.parse(process.argv[1]).expected_title_substring || '')" "${PROBE_JSON}")"
INSPECT_FULL="$(node -e "console.log(JSON.parse(process.argv[1]).inspect_fixture_field_full)" "${PROBE_JSON}")"

node "${ROOT}/scripts/verify-e11-devtools.mjs"
SMOKE_OK=$?

APP_PRESENT=0
APP_PATH=""
if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  APP_PRESENT=1
  APP_PATH="${APP}"
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP_PATH}" APP_PRESENT="${APP_PRESENT}" \
  INSPECT_URL="${INSPECT_URL}" INSPECT_SEL="${INSPECT_SEL}" INSPECT_TITLE="${INSPECT_TITLE}" \
  INSPECT_FULL="${INSPECT_FULL}" SMOKE_OK="${SMOKE_OK}" \
  RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH || null,
    app_present: process.env.APP_PRESENT === '1',
    inspect_fixture_url: process.env.INSPECT_URL,
    inspect_fixture_selector: process.env.INSPECT_SEL,
    expected_title_substring: process.env.INSPECT_TITLE,
    inspect_fixture_field_full: process.env.INSPECT_FULL === 'true',
    e11_smoke_exit: Number(process.env.SMOKE_OK),
    e11_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: verify-e11-devtools başarısız"
  exit 1
fi

echo "OK: CPF-8 R3 E11 field (inspect=${INSPECT_SEL} @ ${INSPECT_URL})"