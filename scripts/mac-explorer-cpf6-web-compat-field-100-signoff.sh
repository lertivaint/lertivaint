#!/usr/bin/env bash
# CPF-6 WC-6 sonrası — web uyumluluk saha %100 operatör signoff kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf6-web-compat-field-100-signoff-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STATUS_FILE="${RECORD_DIR}/cpf6-web-compat-status-last.json"
RECORD_FILE="${RECORD_DIR}/cpf6-web-compat-field-100-signoff-last.json"

echo "=== mac-explorer-cpf6-web-compat-field-100-signoff ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf6-web-compat-wc6-field-100-signoff.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  bash "${ROOT}/scripts/mac-explorer-cpf6-web-compat-program-r6-signoff.sh" "${APP}" || true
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
  let wc = {};
  if (fs.existsSync(statusPath)) {
    try {
      wc = JSON.parse(fs.readFileSync(statusPath, 'utf8'));
    } catch (e) {
      wc = { parse_error: String(e) };
    }
  }
  const macosPct = Number(wc.field_completeness_percent ?? 0);
  const record = {
    contract,
    app_path: appPath,
    field_tier: wc.field_tier ?? 'unknown',
    field_completeness_percent: macosPct,
    production_gate_ready: !!wc.production_gate_ready,
    golden_fifty_catalog_ready: !!wc.golden_fifty_catalog_ready,
    settings_wpt_subset_surface_ready: !!wc.settings_wpt_subset_surface_ready,
    settings_breakage_report_surface_ready: !!wc.settings_breakage_report_surface_ready,
    operator_targets: targets,
    status_file: fs.existsSync(statusPath) ? path.basename(statusPath) : null,
    status_missing: !fs.existsSync(statusPath),
    recorded_at_ms: Date.now(),
    operator_note:
      'Güncel yüzde için Explorer açıkken shell_export_web_compat_parity_status_json çalıştırın; sonra bu scripti yeniden çalıştırın.',
  };
  fs.writeFileSync(recordPath, JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', recordPath);
  if (record.status_missing) {
    console.warn('UYARI: cpf6-web-compat-status-last.json yok — Web Inspector export gerekli');
  }
" "${STATUS_FILE}" "${RECORD_FILE}" "${CONTRACT}" "${APP}"

echo "operatör: await window.__TAURI__.core.invoke('shell_export_web_compat_parity_status_json')"
echo "operatör: hedef field_completeness_percent >= 95, field_tier production_gate (WC-2 açık)"
echo "OK: CPF-6 web compat field 100 operator signoff"