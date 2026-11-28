#!/usr/bin/env bash
# P19 — P0–P18 saha program kaydı (P6 signoff sonrası).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
CONTRACT="mac-osr-field-program-record-p19-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STAMP_FILE="${RECORD_DIR}/mac-osr-tab-sync-signoff.ok"
SYNC_JSON="${RECORD_DIR}/explorer-osr-tab-sync.json"
P6_RECORD="${RECORD_DIR}/explorer-osr-daily-driver-signoff-last.json"
OUT_RECORD="${RECORD_DIR}/explorer-osr-three-layer-program-record-last.json"
STAMP_FILE="${RECORD_DIR}/mac-osr-three-layer-program-signoff.ok"
STAMP_CONTENT="mac-osr-program-signoff-chain-p21-v1"

echo "=== mac-explorer-osr-field-program-record (P19) ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-mac-osr-field-program-record.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS record (repo kapı OK)"
  exit 0
fi

for req in "${STAMP_FILE}" "${SYNC_JSON}" "${P6_RECORD}"; do
  if [[ ! -f "${req}" ]]; then
    echo "HATA: eksik dosya ${req}" >&2
    echo "  önce: bash scripts/mac-explorer-osr-three-layer-program-signoff.sh --mac-field \"${APP}\"" >&2
    exit 2
  fi
done

WAVE_REPO="$(
  grep -A1 'pub(crate) const EXPLORER_SHELL_FIX_WAVE' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" \
    | tail -1 | sed -n 's/.*"\([^"]*\)".*/\1/p'
)"

node -e "
const fs = require('fs');
const syncPath = process.argv[1];
const p6Path = process.argv[2];
const outPath = process.argv[3];
const contract = process.argv[4];
const wave = process.argv[5];
const appPath = process.argv[6];
const sync = JSON.parse(fs.readFileSync(syncPath, 'utf8'));
const p6 = JSON.parse(fs.readFileSync(p6Path, 'utf8'));
if (sync.field_signoff_ready !== true) {
  console.error('HATA: field_signoff_ready=false');
  process.exit(4);
}
if (p6.field_signoff_ready !== true) {
  console.error('HATA: P6 record field_signoff_ready=false');
  process.exit(5);
}
const record = {
  contract,
  program_signoff_contract: p6.contract,
  daily_driver_program_complete_contract: 'mac-osr-daily-driver-program-complete-v1',
  tab_sync_program_complete_contract: 'mac-osr-tab-sync-program-complete-p17-v1',
  three_layer_program_signoff_contract: 'mac-osr-three-layer-program-signoff-p18-v1',
  shell_fix_wave: sync.shell_fix_wave || wave,
  repo_shell_fix_wave: wave,
  field_signoff_ready: true,
  osr_tab_sync_line: sync.osr_tab_sync_line,
  paint_tick_hz_estimate: sync.paint_tick_hz_estimate ?? 0,
  live_frame_hz_estimate: sync.live_frame_hz_estimate ?? 0,
  field_completeness_percent: 100,
  field_tier: 'osr-three-layer-program-pass',
  app_path: appPath,
  prior_program_signoff_record: p6,
  recorded_at_ms: Date.now(),
};
fs.mkdirSync(require('path').dirname(outPath), { recursive: true });
fs.writeFileSync(outPath, JSON.stringify(record, null, 2));
console.log('OK: wrote', outPath);
" "${SYNC_JSON}" "${P6_RECORD}" "${OUT_RECORD}" "${CONTRACT}" "${WAVE_REPO}" "${APP}"

mkdir -p "${RECORD_DIR}"
printf '%s\n' "${STAMP_CONTENT}" > "${STAMP_FILE}"
echo "OK: wrote ${STAMP_FILE}"

echo "operatör: explorer-osr-three-layer-program-record-last.json — P19 saha kapanış"