#!/usr/bin/env bash
# CPF-7 program R4 — referans golden 5 manifest smoke + saha kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf7-extensions-r4-golden-green-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf7-golden-green-field-last.json"
GOLDEN_SMOKE="${ROOT}/scripts/run-extensions-reference-golden-smoke.sh"

echo "=== mac-explorer-cpf7-golden-green-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"

PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf7-golden-green-field-probe.mjs")"
ID_LIMIT="$(node -e "console.log(JSON.parse(process.argv[1]).id_limit)" "${PROBE_JSON}")"

if [[ ! -x "${GOLDEN_SMOKE}" ]]; then
  echo "HATA: missing ${GOLDEN_SMOKE}"
  exit 2
fi

bash "${GOLDEN_SMOKE}"
SMOKE_OK=$?

APP_PRESENT=0
if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  APP_PRESENT=1
  echo "app_ok: ${APP}"
elif [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS app smoke"
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP}" APP_PRESENT="${APP_PRESENT}" \
  ID_LIMIT="${ID_LIMIT}" PROBE_JSON="${PROBE_JSON}" SMOKE_OK="${SMOKE_OK}" \
  RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const probe = JSON.parse(process.env.PROBE_JSON);
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PRESENT === '1' ? process.env.APP_PATH : null,
    app_present: process.env.APP_PRESENT === '1',
    reference_golden_target: probe.reference_golden_target,
    reference_golden_id_count: probe.reference_golden_id_count,
    manifest_entry_count: probe.manifest_entry_count,
    id_limit: Number(process.env.ID_LIMIT),
    golden_green_field_full: probe.golden_green_field_full === true,
    manifest_gate: probe.manifest_gate,
    golden_smoke_exit: Number(process.env.SMOKE_OK),
    golden_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: reference golden smoke başarısız"
  exit 1
fi

echo "OK: CPF-7 R4 golden green field (limit=${ID_LIMIT})"