#!/usr/bin/env bash
# CPF-6 Intel daily driver — web compat program zinciri + Mac field smokes.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf6-intel-field-signoff-smoke ==="
echo "contract: cpf6-web-compat-v1 + cpf6-web-compat-r6-program-v1"

node "${ROOT}/scripts/verify-cpf6-web-compat.mjs"
node "${ROOT}/scripts/verify-cpf6r7-program-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac golden (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/mac-explorer-shell-daily-driver-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf6-golden-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf6-wpt-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf6-golden-fifty-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf6-breakage-field-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf6-web-compat-program-r6-signoff.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf6-web-compat-field-100-signoff.sh" "${APP}"

echo "operatör: shell_export_web_compat_parity_status_json → cpf6-web-compat-status-last.json"
echo "operatör: cpf6-web-compat-program-signoff-last.json — R6 program kapanış"
echo "operatör: cpf6-web-compat-field-100-signoff-last.json — WC-6 saha %100 signoff"
echo "OK: CPF-6 Intel field signoff (repo + daily golden)"