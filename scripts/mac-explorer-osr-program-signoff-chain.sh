#!/usr/bin/env bash
# P21 — OSR üç katman program sign-off zinciri (repo + saha stamp).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
MAC_FIELD=0
STRICT="${LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT:-0}"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --mac-field) MAC_FIELD=1; shift ;;
    -h|--help)
      echo "Usage: $0 [--mac-field] [/Applications/Lertivaint Explorer.app]"
      echo "  STRICT: LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1"
      exit 0
      ;;
    *)
      APP="$1"
      shift
      ;;
  esac
done

echo "=== mac-explorer-osr-program-signoff-chain (P21) ==="
echo "contract: mac-osr-program-signoff-chain-p21-v1"

node "${ROOT}/scripts/verify-mac-osr-program-signoff-chain.mjs"

if [[ "${MAC_FIELD}" != "1" ]]; then
  echo "repo OK: P21 program signoff chain (Mac saha için --mac-field)"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: --mac-field (not macOS)"
  exit 0
fi

bash "${ROOT}/scripts/mac-explorer-osr-three-layer-program-signoff.sh" --mac-field "${APP}"
bash "${ROOT}/scripts/mac-explorer-intel-paste-report.sh" || true

STAMP="${HOME}/Library/Application Support/lertivaint/mac-osr-three-layer-program-signoff.ok"
RECORD="${HOME}/Library/Application Support/lertivaint/explorer-osr-three-layer-program-record-last.json"
if [[ ! -f "${RECORD}" ]]; then
  echo "HATA: P19 kaydı yok: ${RECORD}" >&2
  if [[ "${STRICT}" == "1" ]]; then
    exit 2
  fi
  exit 0
fi
if [[ ! -f "${STAMP}" ]]; then
  echo "HATA: stamp yok: ${STAMP}" >&2
  if [[ "${STRICT}" == "1" ]]; then
    exit 3
  fi
  exit 0
fi

echo "OK: P21 program signoff chain (stamp + P19 record)"