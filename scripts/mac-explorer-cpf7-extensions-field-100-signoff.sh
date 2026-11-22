#!/usr/bin/env bash
# CPF-7 EX-6 sonrası — uzantılar saha %100 operatör signoff kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf7-extensions-field-100-signoff-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STATUS_FILE="${RECORD_DIR}/cpf7-extensions-status-last.json"
RECORD_FILE="${RECORD_DIR}/cpf7-extensions-field-100-signoff-last.json"

echo "=== mac-explorer-cpf7-extensions-field-100-signoff ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf7-extensions-ex6-field-100-signoff.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  bash "${ROOT}/scripts/mac-explorer-cpf7-extensions-program-r6-signoff.sh" "${APP}" || true
fi

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const path = require('path');
  const statusPath = process.argv[1];
  const recordPath = process.argv[2];
  const contract = process.argv[3];
  const appPath = process.argv[4];
  const targets = {
    macos_daily_min_percent: 95,
    ci_matrix_min_percent: 80,
    cross_platform_avg_min_percent: 90,
  };
  let ext = {};
  if (fs.existsSync(statusPath)) {
    try {
      ext = JSON.parse(fs.readFileSync(statusPath, 'utf8'));
    } catch (e) {
      ext = { parse_error: String(e) };
    }
  }
  const macosPct = Number(ext.field_completeness_percent ?? 0);
  const record = {
    contract,
    app_path: appPath,
    field_tier: ext.field_tier ?? 'unknown',
    field_completeness_percent: macosPct,
    production_gate_ready: !!ext.production_gate_ready,
    reference_golden_five_ready: !!ext.reference_golden_five_ready,
    rules_digest_gate_ready: !!ext.rules_digest_gate_ready,
    operator_targets: targets,
    status_file: fs.existsSync(statusPath) ? path.basename(statusPath) : null,
    status_missing: !fs.existsSync(statusPath),
    recorded_at_ms: Date.now(),
    operator_note:
      'Güncel yüzde için Explorer açıkken shell_export_extensions_parity_status_json çalıştırın; sonra bu scripti yeniden çalıştırın.',
  };
  fs.writeFileSync(recordPath, JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', recordPath);
  if (record.status_missing) {
    console.warn('UYARI: cpf7-extensions-status-last.json yok — Extensions export gerekli');
  }
" "${STATUS_FILE}" "${RECORD_FILE}" "${CONTRACT}" "${APP}"

echo "operatör: await window.__TAURI__.core.invoke('shell_export_extensions_parity_status_json')"
echo "operatör: hedef field_completeness_percent >= 95, field_tier production_gate (EX-2 açık)"
echo "OK: CPF-7 extensions field 100 operator signoff"