#!/usr/bin/env bash
# P5 — OSR günlük sürücü sign-off zinciri (P0–P4 repo kapıları + Mac saha).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${DEFAULT_APP}"
CONTRACT="mac-osr-daily-driver-signoff-chain-v1"
MAC_FIELD=false
STRICT=false

for arg in "$@"; do
  case "${arg}" in
    --mac-field) MAC_FIELD=true ;;
    --strict) STRICT=true ;;
    -h | --help)
      echo "usage: $0 [--mac-field] [--strict] [/path/to/Lertivaint Explorer.app]"
      echo "  default: repo verify (rubrics P0–P4)"
      echo "  --mac-field: mac-explorer-osr-tab-field-signoff.sh (Explorer açık + sync json)"
      echo "  --strict: LERTIVAINT_OSR_TAB_SIGNOFF_STRICT=1 ile saha kapısı"
      exit 0
      ;;
    *.app | */*.app) APP="${arg}" ;;
  esac
done

echo "=== mac-explorer-osr-daily-driver-signoff-chain (P5) ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-mac-osr-daily-driver-signoff-chain.mjs"
node "${ROOT}/scripts/verify-mac-osr-tab-sync-signoff.mjs"

if [[ "${MAC_FIELD}" != "true" ]]; then
  echo "repo OK: ${CONTRACT} (Mac saha için --mac-field)"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: --mac-field (not macOS)"
  exit 0
fi

export LERTIVAINT_OSR_TAB_SIGNOFF_STRICT="$([[ "${STRICT}" == true ]] && echo 1 || echo 0)"
echo "not: canlı Explorer açıksa önce omnibox navigate + OSR tık; ardından saha sign-off."
bash "${ROOT}/scripts/mac-explorer-osr-tab-field-signoff.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-full-terminal-diagnose.sh" "${APP}" || true
bash "${ROOT}/scripts/mac-explorer-osr-tab-field-signoff.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-osr-program-signoff.sh" "${APP}"
echo "OK: ${CONTRACT} mac-field + P6 program record"