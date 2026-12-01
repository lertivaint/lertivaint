#!/usr/bin/env bash
# P10 — Mac OSR günlük sürücü program kapanışı (P0–P9 repo + isteğe bağlı saha).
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

echo "=== mac-explorer-osr-daily-driver-program-complete (P10) ==="
echo "contract: mac-osr-daily-driver-program-complete-v1"

node "${ROOT}/scripts/verify-mac-osr-daily-driver-program-complete.mjs"
node "${ROOT}/scripts/verify-mac-osr-tab-sync-program-complete.mjs"
node "${ROOT}/scripts/verify-mac-osr-three-layer-program-signoff.mjs"
bash "${ROOT}/scripts/mac-explorer-osr-program-complete-smoke.sh" "${APP}"
node "${ROOT}/scripts/verify-cpf2-cpf3-tab-sync-bridge.mjs"

if [[ "${MAC_FIELD}" == "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-daily-driver-signoff-chain.sh" --mac-field "${APP}"
fi

echo "OK: Mac OSR daily driver program complete (P10)"