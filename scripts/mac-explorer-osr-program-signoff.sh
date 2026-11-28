#!/usr/bin/env bash
# P6 — OSR Mac günlük sürücü program sign-off kaydı (merge/saha kapanış).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
CONTRACT="mac-osr-program-signoff-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STAMP_FILE="${RECORD_DIR}/mac-osr-tab-sync-signoff.ok"
SYNC_JSON="${RECORD_DIR}/explorer-osr-tab-sync.json"
RECORD_FILE="${RECORD_DIR}/explorer-osr-daily-driver-signoff-last.json"

echo "=== mac-explorer-osr-program-signoff (P6) ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-mac-osr-program-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS record (repo kapı OK)"
  exit 0
fi

if [[ ! -f "${STAMP_FILE}" ]] || [[ ! -f "${SYNC_JSON}" ]]; then
  echo "HATA: stamp veya sync json yok — önce:" >&2
  echo "  bash scripts/mac-explorer-osr-tab-field-signoff.sh \"${APP}\"" >&2
  exit 2
fi

WAVE_REPO="$(
  grep -A1 'pub(crate) const EXPLORER_SHELL_FIX_WAVE' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" \
    | tail -1 | sed -n 's/.*"\([^"]*\)".*/\1/p'
)"

node -e "
const fs = require('fs');
const syncPath = process.argv[1];
const recordPath = process.argv[2];
const contract = process.argv[3];
const chainContract = process.argv[4];
const tabContract = process.argv[5];
const wave = process.argv[6];
const appPath = process.argv[7];
const sync = JSON.parse(fs.readFileSync(syncPath, 'utf8'));
if (sync.field_signoff_ready !== true) {
  console.error('HATA: field_signoff_ready=false');
  process.exit(4);
}
const record = {
  contract,
  chain_contract: chainContract,
  tab_sync_contract: tabContract,
  shell_fix_wave: sync.shell_fix_wave || wave,
  repo_shell_fix_wave: wave,
  field_signoff_ready: true,
  osr_tab_sync_line: sync.osr_tab_sync_line,
  paint_tick_hz_estimate: sync.paint_tick_hz_estimate ?? 0,
  live_frame_hz_estimate: sync.live_frame_hz_estimate ?? 0,
  field_completeness_percent: 100,
  field_tier: 'osr-tab-sync-pass',
  app_path: appPath,
  recorded_at_ms: Date.now(),
};
fs.mkdirSync(require('path').dirname(recordPath), { recursive: true });
fs.writeFileSync(recordPath, JSON.stringify(record, null, 2));
console.log('OK: wrote', recordPath);
" "${SYNC_JSON}" "${RECORD_FILE}" "${CONTRACT}" \
  "mac-osr-daily-driver-signoff-chain-v1" \
  "mac-osr-tab-sync-signoff-v1" \
  "${WAVE_REPO}" "${APP}"

echo "operatör: explorer-osr-daily-driver-signoff-last.json — P6 program kapanış"