#!/usr/bin/env bash
# CPF-8 DT-6 — DT-0…DT-5 repo kapıları + saha %100 signoff kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
MAC_SMOKE=false
CONTRACT="cpf8-devtools-dt6-chain-v1"
FIELD_MIN="${CPF8_FIELD_MACOS_DAILY_MIN_PERCENT:-95}"

for arg in "$@"; do
  case "${arg}" in
    --mac-smoke) MAC_SMOKE=true ;;
    -h | --help)
      echo "usage: $0 [--mac-smoke] [/path/to/Lertivaint Explorer.app]"
      echo "  default: DT-2…DT-5 chain kontratları + verify-cpf8-devtools-dt6-field-100-signoff.mjs"
      echo "  --mac-smoke: mac-explorer-cpf8-devtools-field-100-signoff.sh + cpf8-devtools-field-100-signoff-last.json"
      echo "  hedef: field_completeness_percent >= ${FIELD_MIN} (export sonrası)"
      exit 0
      ;;
    *.app | */*.app) APP="${arg}" ;;
  esac
done

echo "=== mac-explorer-cpf8-dt6-field-100-chain ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf8-devtools-dt2-chain.mjs"
node "${ROOT}/scripts/verify-cpf8-devtools-dt3-chain.mjs"
node "${ROOT}/scripts/verify-cpf8-devtools-dt4-chain.mjs"
node "${ROOT}/scripts/verify-cpf8-devtools-dt5-chain.mjs"
node "${ROOT}/scripts/verify-cpf8-devtools-dt6-field-100-signoff.mjs"

if [[ "${MAC_SMOKE}" == "true" ]]; then
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "skip: --mac-smoke (not macOS)"
    exit 0
  fi
  if [[ ! -d "${APP}" ]]; then
    echo "HATA: missing app ${APP}"
    exit 2
  fi
  bash "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-signoff.sh" "${APP}"
  echo "operatör: cpf8-devtools-field-100-signoff-last.json — field_completeness_percent >= ${FIELD_MIN}"
fi

echo "OK: ${CONTRACT}"