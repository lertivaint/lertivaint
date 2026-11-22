#!/usr/bin/env bash
# CPF-7 program R2 — B10 product smoke + operatör JSON (macOS .app isteğe bağlı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf7-extensions-r2-runtime-host-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf7-runtime-host-field-last.json"
PRODUCT_SMOKE="${ROOT}/scripts/run-extensions-product-smoke.sh"

echo "=== mac-explorer-cpf7-runtime-host-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"

PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf7-runtime-host-field-probe.mjs")"
MVP_ID="$(node -e "console.log(JSON.parse(process.argv[1]).mvp_extension_id)" "${PROBE_JSON}")"
B10_COUNT="$(node -e "console.log(JSON.parse(process.argv[1]).b10_test_count)" "${PROBE_JSON}")"
PRODUCT_SMOKE_FULL="$(node -e "console.log(JSON.parse(process.argv[1]).product_smoke_field_full)" "${PROBE_JSON}")"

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
  MVP_ID="${MVP_ID}" B10_COUNT="${B10_COUNT}" PRODUCT_SMOKE_FULL="${PRODUCT_SMOKE_FULL}" \
  SMOKE_OK="${SMOKE_OK}" RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH || null,
    app_present: process.env.APP_PRESENT === '1',
    mvp_extension_id: process.env.MVP_ID,
    b10_test_count: Number(process.env.B10_COUNT),
    product_smoke_field_full: process.env.PRODUCT_SMOKE_FULL === 'true',
    product_smoke_exit: Number(process.env.SMOKE_OK),
    product_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: run-extensions-product-smoke başarısız"
  exit 1
fi

echo "OK: CPF-7 R2 runtime host field (b10=${B10_COUNT}, mvp=${MVP_ID})"