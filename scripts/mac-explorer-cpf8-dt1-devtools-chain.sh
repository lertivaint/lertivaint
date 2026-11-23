#!/usr/bin/env bash
# CPF-8 DT-1 — repo DevTools zinciri + isteğe bağlı Mac Intel field smokes.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
MAC_SMOKE=false
CONTRACT="cpf8-devtools-dt1-chain-v1"

for arg in "$@"; do
  case "${arg}" in
    --mac-smoke) MAC_SMOKE=true ;;
    -h | --help)
      echo "usage: $0 [--mac-smoke] [/path/to/Lertivaint Explorer.app]"
      echo "  default: verify-cpf8-devtools.mjs (DT-1.1 R0–R6 + C11)"
      echo "  --mac-smoke: + mac-explorer-cpf8-intel-field-signoff-smoke.sh (Darwin + .app)"
      exit 0
      ;;
    *.app | */*.app) APP="${arg}" ;;
  esac
done

echo "=== mac-explorer-cpf8-dt1-devtools-chain ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf8-devtools.mjs"

if [[ "${MAC_SMOKE}" == "true" ]]; then
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "skip: --mac-smoke (not macOS)"
    exit 0
  fi
  if [[ ! -d "${APP}" ]]; then
    echo "HATA: missing app ${APP}"
    exit 2
  fi
  bash "${ROOT}/scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh" "${APP}"
fi

echo "OK: ${CONTRACT}"