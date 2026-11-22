#!/usr/bin/env bash
# CPF-5 program R3 — iki origin multi-tab + operatör kaydı (`active_site_slots` hedef ≥ 2).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf5-sandbox-r3-site-field-v1"
MIN_SLOTS=2
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf5-site-isolation-smoke-last.json"
TAB1_URL="${CPF5_TAB1_URL:-https://example.com/}"
TAB2_URL="${CPF5_TAB2_URL:-https://iana.org/}"

echo "=== mac-explorer-cpf5-site-isolation-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
echo "tab1: ${TAB1_URL}"
echo "tab2: ${TAB2_URL}"

node "${ROOT}/scripts/cpf5-sandbox-r3-site-isolation-mock-smoke.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: mac field (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

LOG_TMP="$(mktemp -t cpf5-site-iso.XXXXXX)"
export CPF1_TAB1_URL="${TAB1_URL}"
export CPF1_TAB2_URL="${TAB2_URL}"
set +e
MULTI_OUT="$(
  bash "${ROOT}/scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh" "${APP}" 2>&1
)"
MULTI_RC=$?
set -e
printf '%s\n' "${MULTI_OUT}" | tee "${LOG_TMP}"

if [[ "${MULTI_RC}" -ne 0 ]]; then
  echo "HATA: multi-tab smoke (rc=${MULTI_RC})"
  exit 4
fi

node "${ROOT}/scripts/cpf5-sandbox-r3-multi-tab-assert.mjs" "${LOG_TMP}"

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const record = {
    contract: process.argv[1],
    app_path: process.argv[2],
    tab1_url: process.argv[3],
    tab2_url: process.argv[4],
    min_active_site_slots: Number(process.argv[5]),
    multi_tab_smoke: 'ok',
    active_site_slots: null,
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.argv[6], JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', process.argv[6]);
" "${CONTRACT}" "${APP}" "${TAB1_URL}" "${TAB2_URL}" "${MIN_SLOTS}" "${RECORD_FILE}"

rm -f "${LOG_TMP}"
echo "OK: CPF-5 R3 site isolation field smoke (hedef active_site_slots >= ${MIN_SLOTS} günlük shell IPC)"