#!/usr/bin/env bash
# CPF-10 Intel daily driver — dağıtım program zinciri + ürün smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf10-intel-field-signoff-smoke ==="
echo "contract: cpf10-intel-field-signoff-v1 (CPF-9 → CPF-10)"

node "${ROOT}/scripts/verify-cpf10-intel-field-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac distribution extras (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/run-distribution-product-smoke.sh"

echo "operatör: shell_distribution_parity_status → cpf10-updater fixture uyumu"
echo "operatör: vitrin updater dry-run → scripts/dry-run-updater-staging.mjs"
echo "OK: CPF-10 Intel field signoff (repo + distribution product smoke)"