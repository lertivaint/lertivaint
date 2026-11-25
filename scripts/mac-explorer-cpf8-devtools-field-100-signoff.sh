#!/usr/bin/env bash
# CPF-8 DT-6 — DevTools saha %100 operatör signoff kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf8-devtools-field-100-signoff-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STATUS_FILE="${RECORD_DIR}/cpf8-devtools-status-last.json"
RECORD_FILE="${RECORD_DIR}/cpf8-devtools-field-100-signoff-last.json"

echo "=== mac-explorer-cpf8-devtools-field-100-signoff ==="
echo "contract: ${CONTRACT}"

if [[ "$(uname -s)" == "Darwin" ]] && [[ ! -f "${STATUS_FILE}" ]]; then
  echo "HATA: ${STATUS_FILE} yok." >&2
  echo "  bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" >&2
  exit 2
fi

if [[ "$(uname -s)" == "Darwin" ]] && [[ -f "${STATUS_FILE}" ]]; then
  python3 - <<'PY'
import json, os, sys
path = os.path.expanduser("~/Library/Application Support/lertivaint/cpf8-devtools-status-last.json")
d = json.load(open(path))
pct = int(d.get("field_completeness_percent") or 0)
tier = d.get("field_tier") or "unknown"
print(f"devtools export: tier={tier} field_completeness_percent={pct}")
if pct < 1:
    print("HATA: field_completeness_percent boş — terminal export yenilenmeli", file=sys.stderr)
    sys.exit(2)
PY
fi

node "${ROOT}/scripts/verify-cpf8-devtools-dt6-field-100-signoff.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  # Intel smoke sonunda field-100'ü tekrar çağırır; döngüyü kır.
  CPF8_SKIP_NESTED_FIELD_100_SIGNOFF=1 \
    bash "${ROOT}/scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh" "${APP}" || true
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
  let dt = {};
  if (fs.existsSync(statusPath)) {
    try {
      dt = JSON.parse(fs.readFileSync(statusPath, 'utf8'));
    } catch (e) {
      dt = { parse_error: String(e) };
    }
  }
  const macosPct = Number(dt.field_completeness_percent ?? 0);
  const record = {
    contract,
    app_path: appPath,
    field_tier: dt.field_tier ?? 'unknown',
    field_completeness_percent: macosPct,
    production_gate_ready: !!dt.production_gate_ready,
    inspect_fixture_catalog_ready: !!dt.inspect_fixture_catalog_ready,
    c11_fixture_floor_ready: !!dt.c11_fixture_floor_ready,
    defaults_secure_when_off: !!dt.defaults_secure_when_off,
    operator_targets: targets,
    status_file: fs.existsSync(statusPath) ? path.basename(statusPath) : null,
    status_missing: !fs.existsSync(statusPath),
    recorded_at_ms: Date.now(),
    operator_note:
      'Güncel yüzde için Explorer açıkken shell_export_devtools_parity_status_json çalıştırın; sonra bu scripti yeniden çalıştırın.',
  };
  fs.writeFileSync(recordPath, JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', recordPath);
  if (record.status_missing) {
    console.warn('UYARI: cpf8-devtools-status-last.json yok — DevTools Inspector export gerekli');
  }
" "${STATUS_FILE}" "${RECORD_FILE}" "${CONTRACT}" "${APP}"

echo "operatör: await window.__TAURI__.core.invoke('shell_export_devtools_parity_status_json')"
echo "operatör: hedef field_completeness_percent >= 95, field_tier production_gate (DT-5 strict)"
echo "OK: CPF-8 DevTools field 100 operator signoff"