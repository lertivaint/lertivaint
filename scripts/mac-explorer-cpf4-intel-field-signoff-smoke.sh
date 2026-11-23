#!/usr/bin/env bash
# CPF-4 Intel daily driver — repo program zinciri + Mac golden akış (R-0 field).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf4-intel-field-signoff-smoke ==="
echo "contract: cpf4-intel-field-signoff-v1 (CPF-3 → CPF-4)"

node "${ROOT}/scripts/verify-cpf4-intel-field-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac golden (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/mac-explorer-shell-daily-driver-smoke.sh" "${APP}"

echo "operatör: SHELL_DAILY_DRIVER_CHECKLIST rubrik ≥74; Ayarlar → Güvenlik sandbox özeti"
echo "OK: CPF-4 Intel field signoff (repo + daily golden)"