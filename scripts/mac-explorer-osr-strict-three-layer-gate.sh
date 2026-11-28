#!/usr/bin/env bash
# P22 — LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT saha kapısı (stamp + P19 kaydı).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
STAMP="${SUPPORT}/mac-osr-three-layer-program-signoff.ok"
RECORD="${SUPPORT}/explorer-osr-three-layer-program-record-last.json"

echo "=== mac-explorer-osr-strict-three-layer-gate (P22) ==="

node "${ROOT}/scripts/verify-mac-osr-holistic-program-complete.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: strict gate (not macOS)"
  exit 0
fi

for req in "${STAMP}" "${RECORD}"; do
  if [[ ! -f "${req}" ]]; then
    echo "HATA: strict gate — eksik ${req}" >&2
    echo "  bash scripts/mac-explorer-osr-holistic-program-complete.sh --mac-field \"${APP}\"" >&2
    exit 2
  fi
done

node -e "
const fs=require('fs');
const rec=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
if(rec.field_signoff_ready!==true||rec.field_completeness_percent!==100){
  console.error('HATA: P19 record field signoff incomplete');
  process.exit(3);
}
console.log('OK: strict three-layer gate (P19 record + stamp)');
" "${RECORD}"