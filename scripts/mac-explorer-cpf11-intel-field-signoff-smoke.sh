#!/usr/bin/env bash
# CPF-11 Intel daily driver — Lertiva Zip/Arc/Page program zinciri + B6 roundtrip.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf11-intel-field-signoff-smoke ==="
echo "contract: cpf11-intel-field-signoff-v1 (CPF-10 → CPF-11)"

node "${ROOT}/scripts/verify-cpf11-intel-field-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac Lertiva extras (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/run-lertiva-roundtrip-smoke.sh"

echo "operatör: shell_lertiva_parity_status → cpf11-roundtrip fixture"
echo "operatör: Zip/Arc/Page mock HTTP → scripts/smoke-integration-mock.mjs"
echo "OK: CPF-11 Intel field signoff (repo + B6 roundtrip smoke)"