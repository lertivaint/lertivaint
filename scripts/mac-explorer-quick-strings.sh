#!/usr/bin/env bash
# Gömülü kabuk UI işaretleri — runtime-probe ile aynı iğneler (0.0.128 dalga).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[quick-strings] yalnızca macOS"
  exit 1
fi

APP="${1:-${ROOT}/pack/Lertivaint Explorer.app}"
BIN="${APP}/Contents/MacOS/explorer-desktop"
if [[ ! -x "${BIN}" ]]; then
  APP="/Applications/Lertivaint Explorer.app"
  BIN="${APP}/Contents/MacOS/explorer-desktop"
fi
if [[ ! -x "${BIN}" ]]; then
  echo "HATA: explorer-desktop yok — yol verin: bash scripts/mac-explorer-quick-strings.sh '/path/Lertivaint Explorer.app'"
  exit 3
fi

UI_QUERY="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"
SRC_WAVE="${UI_QUERY}"

echo "=== mac-explorer-quick-strings ==="
echo "app: ${APP}"
echo "kaynak wave: ${SRC_WAVE:-?}  ui_query: ${UI_QUERY:-?}"
echo ""

STR_TMP="$(mktemp)"
strings "${BIN}" >"${STR_TMP}" || true
# apply-local-build rsync ile günceller; bazı iğneler yalnızca bundle UI'da (ör. chrome-overflow-menu-bind.js).
UI_BUNDLE="${APP}/Contents/Resources/_up_/ui"
if [[ -d "${UI_BUNDLE}" ]]; then
  while IFS= read -r -d '' f; do
    cat "${f}" >>"${STR_TMP}" 2>/dev/null || true
  done < <(find "${UI_BUNDLE}" -type f \( -name '*.js' -o -name '*.html' -o -name '*.css' \) -print0)
fi

probe() {
  local label="$1"
  local needle="$2"
  if grep -Fq "${needle}" "${STR_TMP}"; then
    echo "  OK   ${label}"
    return 0
  fi
  echo "  EKSIK ${label} (${needle})"
  return 1
}

FAIL=0
probe "wave" "${SRC_WAVE:-missing}" || FAIL=1
if [[ -n "${UI_QUERY}" ]]; then
  probe "main.js cache" "main.js?v=${UI_QUERY}" || FAIL=1
else
  echo "  EKSIK main.js cache (UI query okunamadı)"
  FAIL=1
fi
probe "boot flag" "shellBootComplete" || FAIL=1
probe "i18n defer" "const i18nReady = initI18n()" || FAIL=1
probe "CPF-3 diag boot" "shell-fluidity-diag-boot.js" || FAIL=1
probe "CPF-3 Hz toolbar" "shell-fluidity-diag-toolbar" || FAIL=1
probe "CPF-3 Akıcılık flyout" "chrome-overflow-fluidity-flyout" || FAIL=1
probe "CPF-3 fluidity premium" "cpf3-fluidity-chrome-premium-v1" || FAIL=1
probe "CPF-2 multi-tab LVOS" "cpf2-osr-multi-tab-lvos-v1" || FAIL=1
probe "CPF-3 tab-sync bridge" "cpf3-fluidity-tab-sync-v1" || FAIL=1
probe "osr holistic program" "mac-osr-holistic-program-complete-p22-v1" || FAIL=1
probe "osr strict three-layer" "mac-osr-strict-three-layer-gate-p22-v1" || FAIL=1
probe "CPF-3 shm blit cache" "presentOsrLiveFrameFromCachedShmFast" || FAIL=1
probe "S1 progressive nav" "shell-progressive-nav-paint-v1" || FAIL=1
probe "S2 nav pending pump" "shell-nav-pending-paint-s2-v1" || FAIL=1
probe "viewport field diag" "shell-viewport-field-v1" || FAIL=1
probe "session restore IPC" "shell_session_restore_acknowledge" || FAIL=1
probe "session restore CTA" "finalizeSessionRestorePrompt" || FAIL=1
probe "vitrin IPC" "vitrin_latest_release_version" || FAIL=1
probe "overflow default browser" "chrome-overflow-default-browser-promo" || FAIL=1
probe "overflow menu delegate" "overflowActionsBoot" || FAIL=1
probe "overflow menu accel" "data-chrome-menu-accel" || FAIL=1
probe "tab search premium" "chrome-tab-search-scrim" || FAIL=1
probe "tab search rows" "chrome-tab-search-result-title" || FAIL=1
probe "downloads page" "downloads.html" || FAIL=1
probe "downloads navigate" "PRODUCT_DOWNLOADS_HOME" || FAIL=1
probe "permissions page" "permissions.html" || FAIL=1
probe "permissions navigate" "PRODUCT_PERMISSIONS_HOME" || FAIL=1
probe "permissions full page" "chromeSitePermissionsFullPageEnabled" || FAIL=1
probe "embedded chrome exit" "lertivaint-embedded-exit" || FAIL=1
probe "embedded page helper" "isShellEmbeddedChromePageLocation" || FAIL=1

rm -f "${STR_TMP}"

echo ""
if [[ "${FAIL}" -ne 0 ]]; then
  echo "SONUÇ: Eski veya eksik gömülü UI — bash scripts/mac-vitrin-publish-cef-auto.sh && bash scripts/mac-explorer-apply-local-build.sh"
  exit 2
fi
echo "SONUÇ: beklenen UI işaretleri tamam (CPF-3 Hz dahil)."
exit 0