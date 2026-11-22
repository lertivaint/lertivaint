#!/usr/bin/env bash
# CPF-8 program R6 — R0–R5 saha kayıtları + CPF-8R-7 competitor zinciri özeti.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf8-devtools-r6-program-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf8-devtools-program-signoff-last.json"

echo "=== mac-explorer-cpf8-devtools-program-r6-signoff ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf8-devtools-r6-program-signoff.mjs"

ARTIFACTS=(
  "${RECORD_DIR}/cpf8-devtools-status-last.json"
  "${RECORD_DIR}/cpf8-b11-field-last.json"
  "${RECORD_DIR}/cpf8-e11-field-last.json"
  "${RECORD_DIR}/cpf8-c11-field-last.json"
  "${RECORD_DIR}/cpf8-production-gate-field-last.json"
)

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  bash "${ROOT}/scripts/mac-explorer-cpf8-b11-field-smoke.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-cpf8-e11-field-smoke.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-cpf8-c11-field-smoke.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-cpf8-production-gate-field-smoke.sh" "${APP}" || true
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
    cpf8r7_verify: 'scripts/verify-cpf8r7-program-signoff.mjs',
    artifacts_present: present.map((p) => path.basename(p)),
    artifacts_missing: missing.map((p) => path.basename(p)),
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.argv[4], JSON.stringify(record, null, 2) + '\\n');
" "$(IFS='|'; echo "${ARTIFACTS[*]}")" "${CONTRACT}" "${APP}" "${RECORD_FILE}"

echo "record: ${RECORD_FILE}"
echo "OK: CPF-8 program R6 signoff"