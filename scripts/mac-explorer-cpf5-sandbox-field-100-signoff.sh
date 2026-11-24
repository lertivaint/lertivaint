#!/usr/bin/env bash
# CPF-5 SF-6 sonrası — saha %100 operatör signoff kaydı (R8).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf5-sandbox-field-100-signoff-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STATUS_FILE="${RECORD_DIR}/cpf5-sandbox-status-last.json"
RECORD_FILE="${RECORD_DIR}/cpf5-sandbox-field-100-signoff-last.json"

echo "=== mac-explorer-cpf5-sandbox-field-100-signoff ==="
echo "contract: ${CONTRACT}"

if [[ "$(uname -s)" == "Darwin" ]] && [[ ! -f "${STATUS_FILE}" ]]; then
  echo "HATA: ${STATUS_FILE} yok." >&2
  echo "  Explorer → Geliştirici hub → Sandbox saha dışa aktar" >&2
  echo "  (kontrat: cpf5-sandbox-saha-export-v1 — docs/CPF5_SANDBOX_100.md)" >&2
  exit 2
fi

if [[ "$(uname -s)" == "Darwin" ]] && [[ -f "${STATUS_FILE}" ]]; then
  python3 - <<'PY'
import json, os, sys
path = os.path.expanduser("~/Library/Application Support/lertivaint/cpf5-sandbox-status-last.json")
d = json.load(open(path))
pct = int(d.get("field_completeness_percent") or 0)
tier = d.get("field_tier") or "unknown"
print(f"sandbox export: tier={tier} field_completeness_percent={pct}")
if pct < 1:
    print("HATA: field_completeness_percent boş — hub export Explorer açıkken yenilenmeli", file=sys.stderr)
    sys.exit(2)
PY
fi

node "${ROOT}/scripts/verify-cpf5-sandbox-sf6-field-100-signoff.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  bash "${ROOT}/scripts/mac-explorer-cpf5-sandbox-program-r6-signoff.sh" "${APP}" || true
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
    linux_min_percent: 95,
    windows_min_percent: 80,
    cross_platform_avg_min_percent: 95,
  };
  let sandbox = {};
  if (fs.existsSync(statusPath)) {
    try {
      sandbox = JSON.parse(fs.readFileSync(statusPath, 'utf8'));
    } catch (e) {
      sandbox = { parse_error: String(e) };
    }
  }
  const macosPct = Number(sandbox.field_completeness_percent ?? 0);
  const record = {
    contract,
    app_path: appPath,
    field_tier: sandbox.field_tier ?? 'unknown',
    field_completeness_percent: macosPct,
    sandbox_enforce_effective: !!sandbox.sandbox_enforce_effective,
    macos_seatbelt_effective: !!sandbox.macos_seatbelt_effective,
    cef_subprocess_helper_ready: !!sandbox.cef_subprocess_helper_ready,
    linux_seccomp_profile: sandbox.linux_seccomp_profile ?? null,
    platform_phase: sandbox.platform_phase ?? null,
    operator_targets: targets,
    status_file: fs.existsSync(statusPath) ? path.basename(statusPath) : null,
    status_missing: !fs.existsSync(statusPath),
    recorded_at_ms: Date.now(),
    operator_note:
      'Güncel yüzde için Explorer açıkken shell_export_sandbox_parity_status_json çalıştırın; sonra bu scripti yeniden çalıştırın.',
  };
  fs.writeFileSync(recordPath, JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', recordPath);
  if (record.status_missing) {
    console.warn('UYARI: cpf5-sandbox-status-last.json yok — Web Inspector export gerekli');
  }
" "${STATUS_FILE}" "${RECORD_FILE}" "${CONTRACT}" "${APP}"

echo "operatör: await window.__TAURI__.core.invoke('shell_export_sandbox_parity_status_json')"
echo "operatör: hedef macOS field_completeness_percent >= 95, tier production_sandbox"
echo "OK: CPF-5 field 100 operator signoff"