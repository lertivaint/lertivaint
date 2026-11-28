#!/usr/bin/env bash
# Faz 8 — Intel operator autopilot (GUI’siz motor + OSR navigate turu).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz8-intel-autopilot-v1"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
FAZ7_STAMP="${SUPPORT}/mac-faz7-daily-lock-field.ok"
STAMP_NAME="mac-faz8-intel-autopilot-field.ok"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${DEFAULT_APP}"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
SMOKE_JSON="${SUPPORT}/explorer-osr-smoke-result.json"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz8-intel-autopilot-field.sh [--check] [--stamp]"
      echo "       mac-explorer-faz8-intel-autopilot-field.sh /path/Explorer.app [--check] [--stamp]"
      exit 0
      ;;
    *)
      if [[ "${arg}" == *".app"* ]]; then
        APP="${arg}"
      fi
      ;;
  esac
done

FIXTURE="${ROOT}/testdata/osr/mac-explorer-faz8-intel-autopilot-fixture.json"
BLANK_MAX="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).shm_blank_ratio_max)" "${FIXTURE}")"

echo "BEGIN_AGENT_FAZ8_REPORT"
echo "=== mac-explorer-faz8-intel-autopilot-field (${CONTRACT}) ==="
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"
node "${ROOT}/scripts/verify-mac-explorer-faz8-intel-autopilot.mjs"

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
for (const s of j.scenarios) {
  console.log('  '+s.id+': '+s.title);
  console.log('      '+s.steps);
}
" "${FIXTURE}"
  echo ""
  echo "Sonra: bash scripts/mac-explorer-faz8-intel-autopilot-field.sh --check --stamp"
  echo "verdict: PENDING_MANUAL"
  echo "END_AGENT_FAZ8_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ8_REPORT"
  exit 0
fi

if [[ ! -f "${FAZ7_STAMP}" ]]; then
  echo "FAIL: Faz 7 stamp yok — önce: bash scripts/mac-explorer-faz7-daily-lock-field.sh --check --stamp"
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ8_REPORT"
  exit 0
fi

FAIL=0
REPO_WAVE="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"

if [[ ! -f "${NAV_JSON}" ]]; then
  echo "FAIL: ${NAV_JSON} yok — önce: APP=${APP} bash scripts/mac-explorer-intel-operator-autopilot.sh"
  FAIL=1
else
  eval "$(node -e "
const fs=require('fs');
const waveRepo=process.argv[2];
const blankMax=Number(process.argv[3]);
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const wave=j.shell_fix_wave||'';
const ok=j.ok===true;
const w=j.frame_width||0;
const blank=j.shm_blank_ratio;
const waveOk=!waveRepo||wave===waveRepo;
let navOk=ok && w>0;
let blankOk=blank==null?true:blank<=blankMax;
console.log('export NAV_WAVE='+JSON.stringify(wave));
console.log('export NAV_OK='+navOk);
console.log('export BLANK_OK='+blankOk);
console.log('export WAVE_OK='+waveOk);
" "${NAV_JSON}" "${REPO_WAVE}" "${BLANK_MAX}")"
  echo "nav: ok=${NAV_OK} wave=${NAV_WAVE} blank_ok=${BLANK_OK}"
  [[ "${NAV_OK}" == "true" ]] || FAIL=1
  [[ "${BLANK_OK}" == "true" ]] || FAIL=1
  [[ "${WAVE_OK}" == "true" ]] || { echo "FAIL: nav wave ≠ repo"; FAIL=1; }
fi

if [[ -f "${SMOKE_JSON}" ]]; then
  eval "$(node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
const ok=Boolean(j.ok);
const chain=Boolean(j.chain_one_to_one);
console.log('export GUI_OK='+ok);
console.log('export CHAIN_OK='+chain);
" "${SMOKE_JSON}")"
  echo "gui_smoke: ok=${GUI_OK} chain_one_to_one=${CHAIN_OK}"
  [[ "${GUI_OK}" == "true" ]] || FAIL=1
else
  echo "WARN: gui smoke json yok — autopilot tamamlanmamış olabilir"
  FAIL=1
fi

if [[ "${FAIL}" -ne 0 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ8_REPORT"
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "İsteğe bağlı: bash scripts/mac-explorer-intel-operator-autopilot.sh --faz-c"
echo "END_AGENT_FAZ8_REPORT"
exit 0