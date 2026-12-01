#!/usr/bin/env bash
# P4 — Mac OSR tab/viewport/input saha sign-off (repo rubric + isteğe bağlı .app/sync json).
# Kullanım:
#   Explorer açık, Google’da tık + sekme geçişi sonrası:
#   bash scripts/mac-explorer-osr-tab-field-signoff.sh [/Applications/Lertivaint Explorer.app]
# Sıkı kapı: LERTIVAINT_OSR_TAB_SIGNOFF_STRICT=1
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_OSR_TAB_SIGNOFF_STRICT:-0}"
STAMP_NAME="mac-osr-tab-sync-signoff.ok"
STAMP_CONTENT="mac-osr-tab-sync-signoff-v1"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
SYNC_JSON="${SUPPORT}/explorer-osr-tab-sync.json"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"

echo "=== mac-explorer-osr-tab-field-signoff (P4) ==="

node "${ROOT}/scripts/verify-mac-osr-tab-sync-signoff.mjs"

WAVE_REPO="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
echo "repo wave: ${WAVE_REPO}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS .app / sync json (repo rubric OK)"
  exit 0
fi

BIN="${APP}/Contents/MacOS/explorer-desktop"
if [[ ! -f "${BIN}" ]]; then
  echo "WARN: .app ikilisi yok: ${BIN}"
  if [[ "${STRICT}" == "1" ]]; then
    exit 2
  fi
  exit 0
fi

WAVE_STR_TMP="$(mktemp)"
strings "${BIN}" >"${WAVE_STR_TMP}" 2>/dev/null || true
if [[ -n "${WAVE_REPO}" ]] && grep -Fq "${WAVE_REPO}" "${WAVE_STR_TMP}"; then
  echo "OK: kurulu ikili wave eşleşiyor (${WAVE_REPO})"
else
  echo "WARN: kurulu ikili eski dalga — bash scripts/mac-explorer-apply-local-build.sh"
  if [[ "${STRICT}" == "1" ]]; then
    exit 2
  fi
fi
rm -f "${WAVE_STR_TMP}"

if [[ -f "${NAV_JSON}" ]] && grep -q 'deferred-navigate-in-progress' "${NAV_JSON}" 2>/dev/null; then
  echo "HATA: deferred navigate devam ediyor — sayfa yüklenene kadar bekleyin (veya Explorer'ı yeniden başlatın)"
  echo "  sonra: omnibox → Google, OSR canvas tık, bash scripts/mac-explorer-osr-input-diagnose.sh"
  if [[ "${STRICT}" == "1" ]]; then
    exit 5
  fi
  exit 0
fi

if [[ ! -f "${SYNC_JSON}" ]]; then
  echo "skip: ${SYNC_JSON} yok (OSR’ye tıklayın veya kabuk runtime diag açın)"
  if [[ "${STRICT}" == "1" ]]; then
    exit 3
  fi
  exit 0
fi

eval "$(node -e "
const fs=require('fs');
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const ok=j.field_signoff_ready===true;
const hz='paint='+(j.paint_tick_hz_estimate??0).toFixed(1)+' live='+(j.live_frame_hz_estimate??0).toFixed(1);
console.log('export SIGNOFF_READY='+ok);
console.log('export SIGNOFF_HZ='+JSON.stringify(hz));
console.log('export SIGNOFF_FAILURES='+JSON.stringify((j.field_signoff_failures||[]).join(',')));
" "${SYNC_JSON}")"

echo "SIGNOFF field_ready=${SIGNOFF_READY} ${SIGNOFF_HZ} failures=${SIGNOFF_FAILURES}"

if [[ "${SIGNOFF_READY}" != "true" ]]; then
  echo "HATA: field_signoff_ready=false — bash scripts/mac-explorer-osr-input-diagnose.sh"
  if [[ "${SIGNOFF_FAILURES}" == *"input_cef_paint_lag"* ]]; then
    echo "  → Google yüklendikten sonra OSR canvas’a bir kez tıklayın; ardından bu script’i tekrarlayın."
  fi
  exit 4
fi

mkdir -p "${SUPPORT}"
printf '%s\n' "${STAMP_CONTENT}" > "${SUPPORT}/${STAMP_NAME}"
echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
exit 0