#!/usr/bin/env bash
# Kurulu / yerel Explorer ikilisinde gömülü UI işaretlerini terminalden doğrula (WebKit önbellek vs gerçek build).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[runtime-probe] yalnızca macOS"
  exit 1
fi

CARGO_VER="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
UI_QUERY="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"
SRC_WAVE="${UI_QUERY}"
PROBE_APP="${1:-/Applications/Lertivaint Explorer.app}"
BUNDLE_ID="com.lertivaint.explorer"

find_binary() {
  local candidates=()
  while IFS= read -r app; do
    [[ -n "${app}" && -d "${app}" ]] || continue
    local bin="${app}/Contents/MacOS/explorer-desktop"
    [[ -x "${bin}" ]] && candidates+=("${bin}")
  done < <(
    {
      mdfind "kMDItemCFBundleIdentifier == '${BUNDLE_ID}'" 2>/dev/null || true
      find /Applications "${HOME}/Applications" "${ROOT}/pack" "${ROOT}/dist" \
        -maxdepth 4 -path '*/Lertivaint Explorer.app/Contents/MacOS/explorer-desktop' 2>/dev/null || true
      find "${ROOT}/target" -path '*/release/explorer-desktop' -type f 2>/dev/null | head -3
    } | sort -u
  )
  if [[ "${#candidates[@]}" -eq 0 ]]; then
    echo ""
    return 1
  fi
  printf '%s\n' "${candidates[0]}"
}

BIN=""
if [[ -n "${PROBE_APP}" && -x "${PROBE_APP}/Contents/MacOS/explorer-desktop" ]]; then
  BIN="${PROBE_APP}/Contents/MacOS/explorer-desktop"
elif [[ -x "/Applications/Lertivaint Explorer.app/Contents/MacOS/explorer-desktop" ]]; then
  BIN="/Applications/Lertivaint Explorer.app/Contents/MacOS/explorer-desktop"
else
  BIN="$(find_binary || true)"
fi
echo "=== mac-explorer-runtime-probe ==="
echo "probe_app: ${PROBE_APP}"
echo "kaynak: v${CARGO_VER}  wave=${SRC_WAVE:-?}  ui_query=${UI_QUERY:-?}"

if [[ -z "${BIN}" ]]; then
  echo "HATA: explorer-desktop ikilisi yok — önce DMG kur veya: cargo build --release -p explorer-desktop"
  exit 3
fi
echo "ikili: ${BIN}"

STR_TMP="$(mktemp)"
strings "${BIN}" >"${STR_TMP}" || true

check_marker() {
  local label="$1"
  local needle="$2"
  if grep -Fq "${needle}" "${STR_TMP}"; then
    echo "  OK  ${label}: ${needle}"
    return 0
  fi
  echo "  EKSIK  ${label}: ${needle}"
  return 1
}

FAIL=0
check_marker "wave" "${SRC_WAVE:-missing}" || FAIL=1
if [[ -z "${UI_QUERY}" ]]; then
  echo "  EKSIK  main.js cache: (lib.rs SHELL_UI_MAIN_CACHE_QUERY okunamadı)"
  FAIL=1
else
  check_marker "main.js cache" "main.js?v=${UI_QUERY}" || FAIL=1
fi
check_marker "boot flag (JS)" "shellBootComplete" || FAIL=1
check_marker "i18n defer" "const i18nReady = initI18n()" || FAIL=1
check_marker "osr tab signoff" "mac-osr-tab-sync-signoff-v1" || FAIL=1
check_marker "osr ship lock" "mac-osr-ship-lock-p7-v1" || FAIL=1
check_marker "osr intel bridge" "mac-osr-intel-field-bridge-p8-v1" || FAIL=1
check_marker "osr runtime probe" "mac-osr-runtime-probe-p9-v1" || FAIL=1
check_marker "osr same-site tab" "mac-osr-same-site-tab-p11-v1" || FAIL=1
check_marker "osr ui paint guard" "mac-osr-ui-paint-guard-p13-v1" || FAIL=1
check_marker "osr committed tab" "mac-osr-committed-tab-p14-v1" || FAIL=1
check_marker "osr multi window" "mac-osr-multi-window-p15-v1" || FAIL=1
check_marker "osr input cef lag" "mac-osr-input-cef-lag-p16-v1" || FAIL=1
check_marker "osr tab-sync program" "mac-osr-tab-sync-program-complete-p17-v1" || FAIL=1
check_marker "osr three-layer program" "mac-osr-three-layer-program-signoff-p18-v1" || FAIL=1
check_marker "osr field program record" "mac-osr-field-program-record-p19-v1" || FAIL=1
check_marker "osr intel paste bridge" "mac-osr-intel-paste-program-bridge-p20-v1" || FAIL=1
check_marker "osr program signoff chain" "mac-osr-program-signoff-chain-p21-v1" || FAIL=1
check_marker "osr holistic program" "mac-osr-holistic-program-complete-p22-v1" || FAIL=1
check_marker "osr strict three-layer" "mac-osr-strict-three-layer-gate-p22-v1" || FAIL=1
check_marker "cpf2 multi-tab lvos" "cpf2-osr-multi-tab-lvos-v1" || FAIL=1
check_marker "cpf3 tab-sync bridge" "cpf3-fluidity-tab-sync-v1" || FAIL=1

if grep -Fq 'await initI18n()' "${STR_TMP}" && ! grep -Fq 'const i18nReady = initI18n()' "${STR_TMP}"; then
  echo "  UYARI: gömülü main.js hâlâ üst düzey await initI18n kullanıyor olabilir"
  FAIL=1
fi

VER_IN_BIN="$(grep -o "Premium · v[0-9.]*" "${STR_TMP}" 2>/dev/null | head -1 || true)"
echo "strings örnek: ${VER_IN_BIN:-'(ribbon yok)'}"

PERSIST="${HOME}/Library/Application Support/lertivaint/profiles/default/shell-state.json"
if [[ -f "${PERSIST}" ]]; then
  echo "persist: var"
  if command -v jq >/dev/null 2>&1; then
    TC="$(jq '.tabs | length' "${PERSIST}" 2>/dev/null || echo '?')"
    AT="$(jq '.active_tab_id // .activeTabId // empty' "${PERSIST}" 2>/dev/null | head -1)"
    echo "    tabs=${TC} active_tab_id=${AT:-?} (bilgi — gate değil)"
    if [[ "${TC}" == "1" ]]; then
      echo "    not: tek sekme reset / yeni profil sonrası normal; çok sekme için + veya new_tab"
    fi
  else
    echo "    (jq yok — brew install jq)"
  fi
else
  echo "persist: yok (ilk açılış — gate değil)"
fi

echo ""
echo "── Web Inspector (Safari/Chrome Geliştirici Konsolu — zsh DEĞİL) ──"
echo "  Sağ tık veya Geliştirici menüsü → Web Inspector → Konsol"
echo "  v0.0.27+: await window.__TAURI__.core.invoke('shell_runtime_diag')"
echo "  v0.0.26:  await window.__TAURI__.core.invoke('shell_build_identity')"
echo ""
echo "── Terminal trace (Rust new_tab, v0.0.27+ ikili) ──"
echo "  bash scripts/mac-explorer-launch-trace.sh"
echo "  (open -a ortam değişkenini iletmez; yorum satırlarını terminale yapıştırmayın)"

rm -f "${STR_TMP}"

if [[ "${FAIL}" -ne 0 ]]; then
  echo ""
  echo "SONUÇ: Eski gömülü UI — git pull, yeniden publish (v${CARGO_VER}), Applications'a kur."
  exit 2
fi
echo ""
echo "SONUÇ: ikili beklenen UI işaretlerini içeriyor."
echo "not: persist tabs=1 (yukarıdaki persist satırı) gate değil — eski WebKit main.js için dalga 0.0.27+ tam çıkış/yeniden aç."
exit 0