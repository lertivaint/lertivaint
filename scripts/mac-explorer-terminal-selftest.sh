#!/usr/bin/env bash
# Terminal — kurulu ikili, gömülü UI, persist; + sorunu için kök neden özeti.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[selftest] yalnızca macOS"
  exit 1
fi

CARGO_VER="$(grep '^version' "${ROOT}/apps/explorer-desktop/src-tauri/Cargo.toml" 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
WAVE="$(grep 'EXPLORER_SHELL_FIX_WAVE:' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1)"
UI_V="$(grep 'SHELL_UI_MAIN_CACHE_QUERY:' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1)"
[[ -n "${UI_V}" ]] || UI_V="0.0.27-wk-cache-bust"

APP="/Applications/Lertivaint Explorer.app"
PACK="${ROOT}/pack/Lertivaint Explorer.app"
PERSIST="${HOME}/Library/Application Support/lertivaint/profiles/default/shell-state.json"

fail=0
note() { echo "  $*"; }
ok() { echo "  OK  $*"; }
bad() { echo "  FAIL $*"; fail=$((fail + 1)); }

echo "=== mac-explorer-terminal-selftest ==="
echo "kaynak ağaç: Cargo ${CARGO_VER}  wave=${WAVE:-?}  main.js?v=${UI_V}"
echo ""

echo "── 1) Applications .app"
if [[ ! -d "${APP}" ]]; then
  bad "Applications'ta Lertivaint Explorer yok"
  note "→ bash scripts/mac-explorer-apply-local-build.sh"
else
  BID="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "${APP}/Contents/Info.plist" 2>/dev/null || echo '?')"
  AVER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${APP}/Contents/Info.plist" 2>/dev/null || echo '?')"
  note "bundle=${BID}  version=${AVER}"
  if [[ "${BID}" != "com.lertivaint.explorer" ]]; then
    bad "yanlış bundle (eski vitrin id)"
  else
    ok "bundle id"
  fi
  if [[ "${AVER}" != "${CARGO_VER}" ]]; then
    bad "Applications ${AVER} ≠ kaynak ${CARGO_VER} — kurulmadı veya eski"
    note "→ bash scripts/mac-explorer-apply-local-build.sh"
  else
    ok "sürüm ${AVER}"
  fi
  BIN="${APP}/Contents/MacOS/explorer-desktop"
  if [[ ! -x "${BIN}" ]]; then
    bad "explorer-desktop ikilisi yok"
  else
    SZ="$(wc -c <"${BIN}" | tr -d ' ')"
    note "ikili: ${BIN} (${SZ} bayt)"
    S="$(strings "${BIN}" 2>/dev/null || true)"
    if grep -Fq "main.js?v=${UI_V}" <<<"${S}"; then
      ok "gömülü index main.js?v=${UI_V}"
    else
      bad "ikilide main.js?v=${UI_V} yok — publish/apply eksik"
    fi
    if grep -Fq "${WAVE:-0.0.27-wk-cache-bust}" <<<"${S}"; then
      ok "gömülü wave ${WAVE}"
    else
      bad "ikilide wave ${WAVE} yok"
    fi
    if grep -Fq "const i18nReady = initI18n()" <<<"${S}"; then
      ok "gömülü i18nReady defer"
    else
      bad "ikilide i18nReady yok (eski main.js gövdesi)"
    fi
  fi
fi
echo ""

echo "── 2) pack/ (son publish)"
if [[ -d "${PACK}" ]]; then
  PVER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${PACK}/Contents/Info.plist" 2>/dev/null || echo '?')"
  ok "pack v${PVER}"
  if [[ -d "${APP}" ]] && [[ -f "${APP}/Contents/MacOS/explorer-desktop" && -f "${PACK}/Contents/MacOS/explorer-desktop" ]]; then
    ASZ="$(wc -c <"${APP}/Contents/MacOS/explorer-desktop" | tr -d ' ')"
    PSZ="$(wc -c <"${PACK}/Contents/MacOS/explorer-desktop" | tr -d ' ')"
  if [[ "${ASZ}" != "${PSZ}" ]]; then
      bad "Applications ikili (${ASZ} B) ≠ pack (${PSZ} B) — apply-local-build çalışmadı"
    else
      ok "Applications ikili = pack"
    fi
  fi
else
  bad "pack/ yok"
fi
echo ""

echo "── 3) persist (Rust tab sayısı)"
if [[ -f "${PERSIST}" ]]; then
  note "dosya: ${PERSIST}"
  if command -v jq >/dev/null 2>&1; then
    TC="$(jq '.tabs | length' "${PERSIST}" 2>/dev/null || echo '?')"
    AT="$(jq '.active_tab_id // .activeTabId // empty' "${PERSIST}" 2>/dev/null | head -1)"
    note "tabs=${TC} active_tab_id=${AT:-?}"
    if [[ "${TC}" == "1" ]]; then
      note "(tek tab persist — reset sonrası normal; + ile artmalı)"
    fi
  else
    note "(jq yok — tabs sayısı okunamadı)"
  fi
else
  note "persist yok (ilk açılış)"
fi
echo ""

echo "── 4) çalışan süreç"
if pgrep -x explorer-desktop >/dev/null 2>&1; then
  note "$(pgrep -fl explorer-desktop | head -3)"
  RUN="$(pgrep -x explorer-desktop | head -1)"
  if [[ -n "${RUN}" ]]; then
    EXE="$(ps -p "${RUN}" -o comm= 2>/dev/null || true)"
    note "pid ${RUN} exe=${EXE}"
  fi
else
  note "Explorer kapalı"
fi
echo ""

echo "── 5) canlı IPC testi (Terminal DEĞİL — bu adım manuel)"
echo "  A) bash scripts/mac-explorer-launch-trace.sh"
echo "     Uygulama bu pencereden açılır; + tıkla → [explorer-trace] new_tab ..."
echo "  B) Web Inspector Konsol:"
echo "     await window.__TAURI__.core.invoke('shell_runtime_diag')"
echo "     tab_count artmalı; artmıyorsa UI kabuk JS bağlı değil"
echo ""

echo "── 6) hızlı onarım"
echo "  bash scripts/mac-explorer-apply-local-build.sh"
echo ""

if [[ "${fail}" -gt 0 ]]; then
  echo "SONUÇ: ${fail} FAIL — önce apply-local-build, sonra launch-trace ile + test"
  exit 2
fi
echo "SONUÇ: ikili/kurulum tamam. UI hâlâ tek sekme ise launch-trace + shell_runtime_diag."
exit 0