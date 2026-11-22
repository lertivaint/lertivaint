#!/usr/bin/env bash
# CPF-7 program R3 — sideload issue şablonu + operatör saha kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf7-extensions-r3-sideload-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf7-sideload-field-last.json"
EXTENSION_ID="${CPF7_SIDELOAD_EXTENSION_ID:-}"
RULES_SHA="${CPF7_SIDELOAD_RULES_SHA256:-}"

echo "=== mac-explorer-cpf7-sideload-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"

PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf7-sideload-field-probe.mjs")"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "app_ok: ${APP}"
else
  echo "skip: app smoke (missing app or not macOS)"
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP}" EXTENSION_ID="${EXTENSION_ID}" \
  RULES_SHA="${RULES_SHA}" PROBE_JSON="${PROBE_JSON}" RECORD_FILE="${RECORD_FILE}" \
  node -e "
  const fs = require('fs');
  const probe = JSON.parse(process.env.PROBE_JSON);
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH,
    issue_template: probe.issue_template,
    sideload_report_url: probe.sideload_report_url,
    extension_id: process.env.EXTENSION_ID || probe.extension_id || null,
    rules_sha256_hex: process.env.RULES_SHA || probe.rules_sha256_hex || null,
    rules_digest_field_full: probe.rules_digest_field_full === true,
    parity_export_hint: 'shell_export_extensions_parity_status_json',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"
echo "OK: CPF-7 R3 sideload field (extensions-sideload-regression.yml)"