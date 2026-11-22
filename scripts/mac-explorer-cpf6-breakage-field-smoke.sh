#!/usr/bin/env bash
# CPF-6 program R5 — kırılma raporu şablonu + operatör saha kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf6-web-compat-r5-breakage-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf6-breakage-field-last.json"
REGRESSION_URL="${CPF6_BREAKAGE_REGRESSION_URL:-}"
FIXTURE_ID="${CPF6_BREAKAGE_FIXTURE_ID:-}"

echo "=== mac-explorer-cpf6-breakage-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"

PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf6-breakage-field-probe.mjs")"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "app_ok: ${APP}"
else
  echo "skip: app smoke (missing app or not macOS)"
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP}" REGRESSION_URL="${REGRESSION_URL}" \
  FIXTURE_ID="${FIXTURE_ID}" PROBE_JSON="${PROBE_JSON}" RECORD_FILE="${RECORD_FILE}" \
  node -e "
  const fs = require('fs');
  const probe = JSON.parse(process.env.PROBE_JSON);
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH,
    issue_template: probe.issue_template,
    breakage_report_url: probe.breakage_report_url,
    regression_url: process.env.REGRESSION_URL || probe.regression_url || null,
    fixture_id: process.env.FIXTURE_ID || probe.fixture_id || null,
    parity_export_hint: 'shell_export_web_compat_parity_status_json',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"
echo "OK: CPF-6 R5 breakage field (web-compat-regression.yml)"