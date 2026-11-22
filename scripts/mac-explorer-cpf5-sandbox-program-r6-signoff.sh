#!/usr/bin/env bash
# CPF-5 program R6 — R0–R5 saha kayıtları + CPF-5R-7 competitor zinciri özeti.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf5-sandbox-r6-program-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf5-sandbox-program-signoff-last.json"

echo "=== mac-explorer-cpf5-sandbox-program-r6-signoff ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf5-sandbox-r6-program-signoff.mjs"

ARTIFACTS=(
  "${RECORD_DIR}/cpf5-sandbox-status-last.json"
  "${RECORD_DIR}/cpf5-cef-helper-smoke-last.json"
  "${RECORD_DIR}/cpf5-site-isolation-smoke-last.json"
  "${RECORD_DIR}/cpf5-security-panel-smoke-last.json"
  "${RECORD_DIR}/cpf5-seatbelt-smoke-last.json"
)

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  bash "${ROOT}/scripts/mac-explorer-cpf5-cef-helper-smoke.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-cpf5-site-isolation-smoke.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-cpf5-security-panel-field-smoke.sh" || true
  bash "${ROOT}/scripts/mac-explorer-cpf5-seatbelt-field-smoke.sh" "${APP}" || true
fi

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const path = require('path');
  const artifacts = process.argv[1].split('|').filter(Boolean);
  const present = [];
  const missing = [];
  for (const p of artifacts) {
    if (fs.existsSync(p)) present.push(p);
    else missing.push(p);
  }
  const record = {
    contract: process.argv[2],
    app_path: process.argv[3],
    field_program_phases: ['R0','R1','R2','R3','R4','R5','R6'],
    cpf5r7_verify: 'scripts/verify-cpf5r7-program-signoff.mjs',
    artifacts_present: present.map((p) => path.basename(p)),
    artifacts_missing: missing.map((p) => path.basename(p)),
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.argv[4], JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', process.argv[4]);
  if (missing.length) {
    console.warn('UYARI: eksik saha dosyaları:', missing.map((p) => path.basename(p)).join(', '));
  }
" "$(IFS='|'; echo "${ARTIFACTS[*]}")" "${CONTRACT}" "${APP}" "${RECORD_FILE}"

echo "operatör: node scripts/verify-cpf5r7-program-signoff.mjs (competitor R0–R7)"
echo "operatör: shell_export_sandbox_parity_status_json → field_completeness_percent"
echo "OK: CPF-5 program R6 signoff bundle"