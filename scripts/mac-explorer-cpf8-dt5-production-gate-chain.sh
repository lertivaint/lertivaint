#!/usr/bin/env bash
# CPF-8 DT-5 — strict üretim kapısı + isteğe bağlı Mac saha kaydı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
MAC_SMOKE=false
CONTRACT="cpf8-devtools-dt5-chain-v1"

for arg in "$@"; do
  case "${arg}" in
    --mac-smoke) MAC_SMOKE=true ;;
    -h | --help)
      echo "usage: $0 [--mac-smoke] [/path/to/Lertivaint Explorer.app]"
      echo "  default: verify-cpf8-devtools-dt5-production-gate.mjs (repo DT-5.1)"
      echo "  --mac-smoke: CPF8_PRODUCTION_GATE_FIELD_FULL=1 + mac-explorer-cpf8-production-gate-field-smoke.sh"
      echo "  tam strict saha: LERTIVAINT_DEVTOOLS_STRICT=1 ile .app başlatın"
      exit 0
      ;;
    *.app | */*.app) APP="${arg}" ;;
  esac
done

echo "=== mac-explorer-cpf8-dt5-production-gate-chain ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf8-devtools-dt5-production-gate.mjs"

if [[ "${MAC_SMOKE}" == "true" ]]; then
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "skip: --mac-smoke (not macOS)"
    exit 0
  fi
  if [[ ! -d "${APP}" ]]; then
    echo "HATA: missing app ${APP}"
    exit 2
  fi
  export CPF8_PRODUCTION_GATE_FIELD_FULL=1
  bash "${ROOT}/scripts/mac-explorer-cpf8-production-gate-field-smoke.sh" "${APP}"
  echo "operatör: cpf8-production-gate-field-last.json — production_gate_field_full should be true"
fi

echo "OK: ${CONTRACT}"