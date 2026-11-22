#!/usr/bin/env bash
# CPF-6 program R3 — WPT alt küme manifest saha doğrulama + operatör kaydı (tam WPT koşusu değil).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf6-web-compat-r3-wpt-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf6-wpt-field-last.json"

echo "=== mac-explorer-cpf6-wpt-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"

node "${ROOT}/scripts/verify-cpf6-wpt-subset.mjs"
PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf6-wpt-field-probe.mjs")"
TEST_LIMIT="$(node -e "console.log(JSON.parse(process.argv[1]).test_limit)" "${PROBE_JSON}")"
SELECTED_IDS="$(node -e "console.log(JSON.parse(process.argv[1]).selected_test_ids.join('|'))" "${PROBE_JSON}")"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS field record (not Darwin)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP}" TEST_LIMIT="${TEST_LIMIT}" \
  SELECTED_IDS="${SELECTED_IDS}" RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const ids = (process.env.SELECTED_IDS || '').split('|').filter(Boolean);
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH,
    test_limit: Number(process.env.TEST_LIMIT),
    wpt_subset_gate: 'verify-cpf6-wpt-subset.mjs',
    selected_test_ids: ids,
    manifest_smoke: 'ok',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"
echo "OK: CPF-6 R3 WPT field manifest (${TEST_LIMIT} test id)"