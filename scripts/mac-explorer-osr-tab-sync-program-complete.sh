#!/usr/bin/env bash
# P17 — OSR üç katman sekme program kapanışı (P11–P16 repo + isteğe bağlı saha).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
MAC_FIELD=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --mac-field) MAC_FIELD=1; shift ;;
    -h|--help)
      echo "Usage: $0 [--mac-field] [/Applications/Lertivaint Explorer.app]"
      exit 0
      ;;
    *)
      APP="$1"
      shift
      ;;
  esac
done

echo "=== mac-explorer-osr-tab-sync-program-complete (P17) ==="
echo "contract: mac-osr-tab-sync-program-complete-p17-v1"

node "${ROOT}/scripts/verify-mac-osr-tab-sync-program-complete.mjs"
for v in \
  verify-mac-osr-same-site-multi-tab.mjs \
  verify-mac-osr-ui-paint-guard.mjs \
  verify-mac-osr-committed-tab-telemetry.mjs \
  verify-mac-osr-multi-window-routing.mjs \
  verify-mac-osr-input-cef-lag.mjs; do
  node "${ROOT}/scripts/${v}"
done
node "${ROOT}/scripts/verify-cpf2-cpf3-tab-sync-bridge.mjs"

if [[ "${MAC_FIELD}" == "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-daily-driver-signoff-chain.sh" --mac-field "${APP}"
fi

echo "OK: Mac OSR tab-sync program complete (P11–P16)"