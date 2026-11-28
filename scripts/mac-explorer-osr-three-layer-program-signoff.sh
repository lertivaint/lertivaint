#!/usr/bin/env bash
# P18 — OSR üç katman holistik program sign-off (P10 günlük + P17 sekme zinciri).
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

echo "=== mac-explorer-osr-three-layer-program-signoff (P18) ==="
echo "contract: mac-osr-three-layer-program-signoff-p18-v1"

node "${ROOT}/scripts/verify-mac-osr-three-layer-program-signoff.mjs"
if [[ "${MAC_FIELD}" == "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-daily-driver-program-complete.sh" --mac-field "${APP}"
  bash "${ROOT}/scripts/mac-explorer-osr-field-program-record.sh" "${APP}"
else
  bash "${ROOT}/scripts/mac-explorer-osr-daily-driver-program-complete.sh" "${APP}"
fi

echo "OK: Mac OSR three-layer program sign-off (P0–P17)"