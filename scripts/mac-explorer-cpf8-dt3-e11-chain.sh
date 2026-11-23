#!/usr/bin/env bash
# CPF-8 DT-3 — E11 inspect fixture + isteğe bağlı Mac saha kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
MAC_SMOKE=false
CONTRACT="cpf8-devtools-dt3-chain-v1"

for arg in "$@"; do
  case "${arg}" in
    --mac-smoke) MAC_SMOKE=true ;;
    -h | --help)
      echo "usage: $0 [--mac-smoke] [/path/to/Lertivaint Explorer.app]"
      echo "  default: verify-cpf8-devtools-dt3-e11-production-gate.mjs (repo DT-3.1)"
      echo "  --mac-smoke: CPF8_E11_FIELD_INSPECT_FULL=1 + mac-explorer-cpf8-e11-field-smoke.sh"
      exit 0
      ;;
    *.app | */*.app) APP="${arg}" ;;
  esac
done

echo "=== mac-explorer-cpf8-dt3-e11-chain ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf8-devtools-dt3-e11-production-gate.mjs"

if [[ "${MAC_SMOKE}" == "true" ]]; then
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "skip: --mac-smoke (not macOS)"
    exit 0
  fi
  if [[ ! -d "${APP}" ]]; then
    echo "HATA: missing app ${APP}"
    exit 2
  fi
  export CPF8_E11_FIELD_INSPECT_FULL=1
  bash "${ROOT}/scripts/mac-explorer-cpf8-e11-field-smoke.sh" "${APP}"
  echo "operatör: cpf8-e11-field-last.json — inspect_fixture_field_full should be true"
fi

echo "OK: ${CONTRACT}"