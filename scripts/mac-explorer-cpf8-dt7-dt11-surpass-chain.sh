#!/usr/bin/env bash
# CPF-8 DT-12 — DT-7…DT-11 repo signoff + isteğe bağlı Mac apply/smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="cpf8-dt12-chrome-surpass-signoff-v1"
MAC_SMOKE=false
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${DEFAULT_APP}"

for arg in "$@"; do
  case "${arg}" in
    --mac-smoke) MAC_SMOKE=true ;;
    -h | --help)
      echo "usage: $0 [--mac-smoke] [/path/to/Lertivaint Explorer.app]"
      echo "  repo: verify-cpf8-dt12-chrome-surpass-signoff.mjs (DT-7…DT-11 + Playwright)"
      echo "  --mac-smoke: mac-explorer-apply-local-build.sh + quick-strings (Darwin only)"
      exit 0
      ;;
    *.app | */*.app) APP="${arg}" ;;
  esac
done

echo "=== mac-explorer-cpf8-dt7-dt11-surpass-chain ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf8-dt12-chrome-surpass-signoff.mjs"

if [[ "${MAC_SMOKE}" == "true" ]]; then
  if [[ "$(uname -s)" != "Darwin" ]]; then
    echo "skip: --mac-smoke (not macOS)"
    exit 0
  fi
  bash "${ROOT}/scripts/mac-explorer-apply-local-build.sh"
  if [[ -x "${ROOT}/scripts/mac-explorer-quick-strings.sh" ]]; then
    bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${APP}" || true
  fi
  echo "operatör: saha için cpf8-devtools-field-100-signoff-last.json (field_completeness_percent ≥ hedef)"
fi

echo "OK: ${CONTRACT}"