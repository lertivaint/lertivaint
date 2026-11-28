#!/usr/bin/env bash
# Faz 3 — Mac OSR UI canvas / SHM görünürlük saha protokolü (Intel: chain-only surface).
# Kullanım:
#   bash scripts/mac-explorer-faz3-ui-canvas-field.sh
#   bash scripts/mac-explorer-faz3-ui-canvas-field.sh --check [--stamp]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz3-ui-canvas-v1"
APP="${LERTIVAINT_EXPLORER_APP:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_FAZ3_UI_CANVAS_STRICT:-0}"
STAMP_NAME="mac-faz3-ui-canvas-field.ok"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
SYNC_JSON="${SUPPORT}/explorer-osr-tab-sync.json"
SMOKE_JSON="${SUPPORT}/explorer-osr-smoke-result.json"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz3-ui-canvas-field.sh [--check] [--stamp]"
      exit 0
      ;;
  esac
done

BLANK_MAX="$(node -e "console.log(JSON.parse(require('fs').readFileSync('${ROOT}/testdata/osr/mac-explorer-faz3-ui-canvas-fixture.json','utf8')).shm_blank_ratio_max)")"

echo "BEGIN_AGENT_FAZ3_REPORT"
echo "=== mac-explorer-faz3-ui-canvas-field (${CONTRACT}) ==="
WAVE_REPO="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
ARCH="$(uname -m 2>/dev/null || echo unknown)"
echo "repo_wave: ${WAVE_REPO}"
echo "arch: ${ARCH}"
echo "app: ${APP}"

node "${ROOT}/scripts/verify-mac-explorer-faz3-ui-canvas.mjs"

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "--- Manuel senaryolar (Explorer açık, Faz 0 ALIGNED) ---"
  node -e "
const fs=require('fs');
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
for (const s of j.scenarios) {
  console.log('  '+s.id+': '+s.title);
  console.log('      '+s.steps);
}
" "${ROOT}/testdata/osr/mac-explorer-faz3-ui-canvas-fixture.json"
  echo ""
  echo "Sonra:"
  echo "  bash scripts/mac-explorer-osr-input-diagnose.sh"
  echo "  bash scripts/mac-explorer-faz3-ui-canvas-field.sh --check --stamp"
  echo "verdict: PENDING_MANUAL"
  echo "END_AGENT_FAZ3_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: --check requires macOS"
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ3_REPORT"
  exit 0
fi

FAIL=0

if [[ ! -f "${NAV_JSON}" ]]; then
  echo "FAIL: ${NAV_JSON} yok — google.com OSR yükle"
  FAIL=1
else
  eval "$(node -e "
const fs=require('fs');
const waveRepo=process.argv[2];
const blankMax=Number(process.argv[3]);
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const wave=j.shell_fix_wave||'';
const ok=j.ok===true;
const backend=j.paint_backend||'';
const path=j.osr_full_shm_path||'';
const w=j.frame_width||0;
const h=j.frame_height||0;
const blank=j.shm_blank_ratio;
const waveOk=wave===waveRepo;
let navOk=ok && backend && path && w>0 && h>0;
let blankOk=blank==null?true:blank<=blankMax;
console.log('export NAV_WAVE='+JSON.stringify(wave));
console.log('export NAV_WAVE_OK='+waveOk);
console.log('export NAV_OK='+navOk);
console.log('export NAV_BLANK='+JSON.stringify(blank));
console.log('export NAV_BLANK_OK='+blankOk);
console.log('export NAV_HINT='+JSON.stringify(j.operator_hint||''));
" "${NAV_JSON}" "${WAVE_REPO}" "${BLANK_MAX}")"

  echo "nav: wave=${NAV_WAVE} ok=${NAV_OK} blank=${NAV_BLANK:-?} hint=${NAV_HINT:-}"
  [[ "${NAV_WAVE_OK}" == "true" ]] || { echo "WARN: nav dalga uyumsuz"; [[ "${STRICT}" == "1" ]] && FAIL=1; }
  [[ "${NAV_OK}" == "true" ]] || { echo "FAIL: nav OSR paint zinciri"; FAIL=1; }
  [[ "${NAV_BLANK_OK}" == "true" ]] || { echo "FAIL: shm_blank_ratio > ${BLANK_MAX} (siyah kare)"; FAIL=1; }
fi

if [[ -f "${SYNC_JSON}" ]]; then
  eval "$(node -e "
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
console.log('export SYNC_READY='+(j.field_signoff_ready===true));
console.log('export SYNC_FAILURES='+JSON.stringify((j.field_signoff_failures||[]).join(',')||'none'));
" "${SYNC_JSON}")"
  echo "tab-sync: field_ready=${SYNC_READY} failures=${SYNC_FAILURES}"
  [[ "${SYNC_READY}" == "true" ]] || {
    echo "FAIL: tab-sync signoff (C4 — aktif sekmede OSR tık)"
    FAIL=1
  }
else
  echo "WARN: ${SYNC_JSON} yok — C4 için OSR tık sonrası tekrarlayın"
  [[ "${STRICT}" == "1" ]] && FAIL=1
fi

if [[ -f "${SMOKE_JSON}" ]] && command -v jq >/dev/null 2>&1; then
  CHAIN="$(jq -r '.chain_one_to_one // false' "${SMOKE_JSON}" 2>/dev/null || echo false)"
  HUD="$(jq -r '.hud_chain_ready // false' "${SMOKE_JSON}" 2>/dev/null || echo false)"
  SURF="$(jq -r '.surface_visible // false' "${SMOKE_JSON}" 2>/dev/null || echo false)"
  echo "gui_smoke (cached): chain=${CHAIN} hud=${HUD} surface_visible=${SURF}"
  if [[ "${ARCH}" == "x86_64" || "${ARCH}" == "i386" ]]; then
  if [[ "${CHAIN}" == "true" && "${HUD}" == "true" ]]; then
    echo "OK: Intel chain-only GUI smoke kaydı"
  else
    echo "note: Intel surface_visible=false kabul; isteğe bağlı C5 ile smoke yenile"
  fi
  elif [[ "${CHAIN}" == "true" && "${HUD}" == "true" && "${SURF}" == "true" ]]; then
    echo "OK: arm64 surface_visible smoke"
  fi
fi

if [[ "${FAIL}" -ne 0 ]]; then
  echo ""
  echo "Kök neden ipuçları:"
  echo "  • Siyah viewport: blank_ratio, CEF paint, apply-local-build"
  echo "  • IPC kabul / sayfa tepkisiz: koordinat/zoom, canvas z-index (premium-v2 osr-stage)"
  echo "verdict: FAIL_UI_CANVAS"
  echo "END_AGENT_FAZ3_REPORT"
  [[ "${STRICT}" == "1" ]] && exit 4
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "END_AGENT_FAZ3_REPORT"
exit 0