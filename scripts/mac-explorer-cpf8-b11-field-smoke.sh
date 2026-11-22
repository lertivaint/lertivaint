#!/usr/bin/env bash
# CPF-8 program R2 — B11 health smoke + operatör JSON (macOS .app isteğe bağlı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf8-devtools-r2-b11-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf8-b11-field-last.json"

echo "=== mac-explorer-cpf8-b11-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "b11_smoke_script: scripts/verify-b11-devtools-smoke.mjs"
echo "app: ${APP}"

PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf8-b11-field-probe.mjs")"
DEFAULT_PORT="$(node -e "console.log(JSON.parse(process.argv[1]).default_devtools_port)" "${PROBE_JSON}")"
B11_COUNT="$(node -e "console.log(JSON.parse(process.argv[1]).b11_test_count)" "${PROBE_JSON}")"
PRODUCT_SMOKE_FULL="$(node -e "console.log(JSON.parse(process.argv[1]).b11_product_smoke_field_full)" "${PROBE_JSON}")"
PRODUCT_SMOKE="${ROOT}/scripts/run-devtools-product-smoke.sh"

if [[ ! -x "${PRODUCT_SMOKE}" ]]; then
  echo "HATA: missing ${PRODUCT_SMOKE}"
  exit 2
fi

bash "${PRODUCT_SMOKE}"
SMOKE_OK=$?

APP_PRESENT=0
APP_PATH=""
if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  APP_PRESENT=1
  APP_PATH="${APP}"
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP_PATH}" APP_PRESENT="${APP_PRESENT}" \
  DEFAULT_PORT="${DEFAULT_PORT}" B11_COUNT="${B11_COUNT}" PRODUCT_SMOKE_FULL="${PRODUCT_SMOKE_FULL}" \
  SMOKE_OK="${SMOKE_OK}" RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH || null,
    app_present: process.env.APP_PRESENT === '1',
    default_devtools_port: Number(process.env.DEFAULT_PORT),
    b11_test_count: Number(process.env.B11_COUNT),
    b11_product_smoke_field_full: process.env.PRODUCT_SMOKE_FULL === 'true',
    product_smoke_script: 'scripts/run-devtools-product-smoke.sh',
    b11_smoke_exit: Number(process.env.SMOKE_OK),
    b11_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: verify-b11-devtools-smoke başarısız"
  exit 1
fi

echo "OK: CPF-8 R2 B11 field (b11=${B11_COUNT}, port=${DEFAULT_PORT})"