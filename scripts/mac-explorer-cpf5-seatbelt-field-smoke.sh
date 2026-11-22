#!/usr/bin/env bash
# CPF-5 program R5 — seatbelt profil + opt-in env saha kaydı (günlük enforce kapalı kalır).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf5-sandbox-r5-seatbelt-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf5-seatbelt-smoke-last.json"
PROFILE="${ROOT}/docs/macos-renderer-seatbelt.sb"
OPTIN_ENV="LERTIVAINT_MACOS_SEATBELT_RENDERER"
ENFORCE_ENV="LERTIVAINT_SANDBOX_ENFORCE"

echo "=== mac-explorer-cpf5-seatbelt-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "profile: ${PROFILE}"
echo "default (SF-2): Ayarlar Üretim sandbox=1; opt-out: ${OPTIN_ENV}=0 + ${ENFORCE_ENV}=0"

node "${ROOT}/scripts/cpf5-sandbox-r5-seatbelt-mock-smoke.mjs"

PROFILE_OK=0
if [[ -f "${PROFILE}" ]]; then
  if grep -q '(version 1)' "${PROFILE}" && grep -q '(deny default)' "${PROFILE}"; then
    PROFILE_OK=1
  fi
fi
if [[ "${PROFILE_OK}" -ne 1 ]]; then
  echo "HATA: seatbelt profile contract"
  exit 3
fi

APP_PROFILE=""
if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  APP_PROFILE="$(find "${APP}/Contents/Resources" -name 'macos-renderer-seatbelt.sb' 2>/dev/null | head -1 || true)"
fi

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const record = {
    contract: process.argv[1],
    app_path: process.argv[2],
    profile_repo: process.argv[3],
    profile_bundled: process.argv[4] || null,
    seatbelt_optin_env: process.argv[5],
    sandbox_enforce_env: process.argv[6],
    daily_default: { production_sandbox_enabled: '1', [process.argv[5]]: '1', [process.argv[6]]: '1' },
    advanced_field: { [process.argv[5]]: '1', [process.argv[6]]: '1' },
    macos_seatbelt_effective_ipc_hint: 'shell_sandbox_parity_status.macos_seatbelt_effective',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.argv[7], JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', process.argv[7]);
" "${CONTRACT}" "${APP}" "${PROFILE}" "${APP_PROFILE}" "${OPTIN_ENV}" "${ENFORCE_ENV}" "${RECORD_FILE}"

echo "OK: CPF-5 R5 seatbelt field smoke (profil hazır; opt-in kullanıcı/saha)"