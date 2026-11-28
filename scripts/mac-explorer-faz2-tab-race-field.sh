#!/usr/bin/env bash
# Faz 2 — Mac OSR tab race saha protokolü (üç katman async sekme).
# Kullanım:
#   bash scripts/mac-explorer-faz2-tab-race-field.sh              # senaryoları yazdır
#   bash scripts/mac-explorer-faz2-tab-race-field.sh --check      # JSON rubric (senaryo sonrası)
#   bash scripts/mac-explorer-faz2-tab-race-field.sh --check --stamp
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz2-tab-race-v1"
APP="${LERTIVAINT_EXPLORER_APP:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_FAZ2_TAB_RACE_STRICT:-0}"
STAMP_NAME="mac-faz2-tab-race-field.ok"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
SYNC_JSON="${SUPPORT}/explorer-osr-tab-sync.json"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz2-tab-race-field.sh [--check] [--stamp]"
      exit 0
      ;;
  esac
done

echo "BEGIN_AGENT_FAZ2_REPORT"
echo "=== mac-explorer-faz2-tab-race-field (${CONTRACT}) ==="
WAVE_REPO="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
echo "repo_wave: ${WAVE_REPO}"
echo "app: ${APP}"

node "${ROOT}/scripts/verify-mac-explorer-faz2-tab-race.mjs"

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "--- Manuel senaryolar (sırayla, Explorer açık) ---"
  node -e "
const fs=require('fs');
const p=require('path').join(process.argv[1],'testdata/osr/mac-explorer-faz2-tab-race-fixture.json');
const j=JSON.parse(fs.readFileSync(p,'utf8'));
for (const s of j.scenarios) {
  console.log('  '+s.id+': '+s.title);
  console.log('      '+s.steps);
}
" "${ROOT}"
  echo ""
  echo "Bittiğinde:"
  echo "  bash scripts/mac-explorer-osr-input-diagnose.sh"
  echo "  bash scripts/mac-explorer-faz2-tab-race-field.sh --check"
  echo "Sıkı kapı: LERTIVAINT_FAZ2_TAB_RACE_STRICT=1"
  echo "verdict: PENDING_MANUAL"
  echo "END_AGENT_FAZ2_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: --check requires macOS field JSON"
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ2_REPORT"
  exit 0
fi

if [[ -f "${NAV_JSON}" ]] && grep -q 'deferred-navigate-in-progress' "${NAV_JSON}" 2>/dev/null; then
  echo "FAIL: deferred navigate hâlâ aktif (${NAV_JSON})"
  echo "verdict: FAIL_DEFERRED_NAV"
  echo "END_AGENT_FAZ2_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 5; fi
  exit 0
fi

if [[ ! -f "${SYNC_JSON}" ]]; then
  echo "FAIL: ${SYNC_JSON} yok — senaryolardan sonra OSR tıklayın veya runtime diag açın"
  echo "verdict: FAIL_NO_SYNC_JSON"
  echo "END_AGENT_FAZ2_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 3; fi
  exit 0
fi

eval "$(node -e "
const fs=require('fs');
const root=process.argv[1];
const syncPath=process.argv[2];
const waveRepo=process.argv[3];
const j=JSON.parse(fs.readFileSync(syncPath,'utf8'));
const wave=j.shell_fix_wave||'';
const ok=j.field_signoff_ready===true;
const failures=(j.field_signoff_failures||[]).join(',')||'none';
const hz='paint='+(j.paint_tick_hz_estimate??0).toFixed(1)+' live='+(j.live_frame_hz_estimate??0).toFixed(1);
const waveOk=wave===waveRepo;
console.log('export SIGNOFF_READY='+ok);
console.log('export SIGNOFF_FAILURES='+JSON.stringify(failures));
console.log('export SIGNOFF_HZ='+JSON.stringify(hz));
console.log('export FIELD_WAVE='+JSON.stringify(wave));
console.log('export WAVE_OK='+waveOk);
if(!waveOk){ console.log('export WAVE_WARN=1'); }
" "${ROOT}" "${SYNC_JSON}" "${WAVE_REPO}")"

echo "sync shell_fix_wave: ${FIELD_WAVE}"
echo "SIGNOFF field_ready=${SIGNOFF_READY} ${SIGNOFF_HZ} failures=${SIGNOFF_FAILURES}"

if [[ "${WAVE_OK}" != "true" ]]; then
  echo "WARN: sync dalgası repo ile farklı — apply-local-build veya tam çıkış/yeniden aç"
  if [[ "${STRICT}" == "1" ]]; then
    echo "verdict: FAIL_WAVE_MISMATCH"
    echo "END_AGENT_FAZ2_REPORT"
    exit 2
  fi
fi

if [[ "${SIGNOFF_READY}" != "true" ]]; then
  echo "FAIL: field_signoff_ready=false (tab race rubric)"
  if [[ "${SIGNOFF_FAILURES}" == *"input_wrong_tab"* ]]; then
    echo "  → S7: aktif sekmede OSR tık; 0.0.179+ apply-local-build ile cross-tab stale input yok sayılır"
    echo "  → diagnose: last input tab vs active (explorer-osr-last-input.json)"
  fi
  if [[ "${SIGNOFF_FAILURES}" == *"input_cef_paint_lag"* ]]; then
    echo "  → Google yüklendikten sonra aktif sekmede OSR tık"
  fi
  echo "verdict: FAIL_TAB_SYNC"
  echo "END_AGENT_FAZ2_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 4; fi
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "END_AGENT_FAZ2_REPORT"
exit 0