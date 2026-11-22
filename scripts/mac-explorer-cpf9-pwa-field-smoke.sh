#!/usr/bin/env bash
# CPF-9 SP-3 — PWA manifest + SW install saha kaydı (macOS .app isteğe bağlı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf9-sync-pwa-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf9-pwa-field-last.json"

echo "=== mac-explorer-cpf9-pwa-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
# SP-3 tam install doğrulama: CPF9_PWA_FIELD_INSTALL_FULL=1 (opsiyonel)

PROBE_JSON="$(
  CPF9_PWA_FIELD_INSTALL_FULL="${CPF9_PWA_FIELD_INSTALL_FULL:-}" \
    node "${ROOT}/scripts/mac-explorer-cpf9-pwa-field-probe.mjs"
)"

node "${ROOT}/scripts/verify-e13-sync-pwa.mjs"
SMOKE_OK=$?

APP_PRESENT=0
APP_PATH=""
if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  APP_PRESENT=1
  APP_PATH="${APP}"
fi

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP_PATH}" APP_PRESENT="${APP_PRESENT}" \
  PROBE_JSON="${PROBE_JSON}" SMOKE_OK="${SMOKE_OK}" RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const probe = JSON.parse(process.env.PROBE_JSON);
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH || null,
    app_present: process.env.APP_PRESENT === '1',
    manifest_path: probe.manifest_path,
    service_worker_path: probe.service_worker_path,
    opt_in_local_storage_key: probe.opt_in_local_storage_key,
    expected_short_name: probe.expected_short_name,
    expected_display: probe.expected_display,
    pwa_install_field_full: probe.pwa_install_field_full === true,
    e13_smoke_exit: Number(process.env.SMOKE_OK),
    e13_smoke_passed: process.env.SMOKE_OK === '0',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${SMOKE_OK}" -ne 0 ]]; then
  echo "HATA: verify-e13-sync-pwa başarısız"
  exit 1
fi

echo "OK: CPF-9 SP-3 PWA field install"