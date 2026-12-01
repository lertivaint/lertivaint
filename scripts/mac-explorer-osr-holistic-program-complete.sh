#!/usr/bin/env bash
# P22 — OSR üç katman holistik program kapanışı (P0–P21 repo + isteğe bağlı saha).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
MAC_FIELD=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --mac-field) MAC_FIELD=1; shift ;;
    -h|--help)
      echo "Usage: $0 [--mac-field] [/Applications/Lertivaint Explorer.app]"
      echo "  Ship gate: LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1 (see intel-daily-ship-gate)"
      exit 0
      ;;
    *)
      APP="$1"
      shift
      ;;
  esac
done

echo "=== mac-explorer-osr-holistic-program-complete (P22) ==="
echo "contract: mac-osr-holistic-program-complete-p22-v1"

node "${ROOT}/scripts/verify-mac-osr-holistic-program-complete.mjs"
node "${ROOT}/scripts/verify-cpf2-cpf3-tab-sync-bridge.mjs"
bash "${ROOT}/scripts/mac-explorer-osr-program-signoff-chain.sh"

if [[ "${MAC_FIELD}" == "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-program-signoff-chain.sh" --mac-field "${APP}"
fi

echo "OK: Mac OSR holistic program complete (P0–P21)"