#!/usr/bin/env bash
# Yayından sonra pack/ → /Applications (yanlış DMG mount kopyasını önler).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[install-applications] yalnızca macOS"
  exit 1
fi

CARGO_VER="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')"
TARGET="/Applications/Lertivaint Explorer.app"
BUNDLE_ID="com.lertivaint.explorer"
LEGACY_BUNDLE_ID="xyz.lertivault.explorer.dev"
PACK_APP="${ROOT}/pack/Lertivaint Explorer.app"

plist_trim() {
  /usr/libexec/PlistBuddy -c "$2" "$1" 2>/dev/null | tr -d '\r\n'
}

app_meta() {
  local app="$1"
  local plist="${app}/Contents/Info.plist"
  [[ -f "${plist}" ]] || return 1
  local bid ver
  bid="$(plist_trim "${plist}" 'Print :CFBundleIdentifier')"
  ver="$(plist_trim "${plist}" 'Print :CFBundleShortVersionString')"
  printf '%s\t%s' "${bid}" "${ver}"
}

pick_source_app() {
  local arg="${1:-}"
  if [[ -n "${arg}" && -d "${arg}" ]]; then
    printf '%s\n' "${arg}"
    return 0
  fi
  if [[ -d "${PACK_APP}" ]]; then
    printf '%s\n' "${PACK_APP}"
    return 0
  fi
  local best_app="" best_ver="0.0.0"
  local vol app bid ver
  for vol in /Volumes/Lertivaint Explorer*; do
    [[ -d "${vol}" ]] || continue
    app="${vol}/Lertivaint Explorer.app"
    [[ -d "${app}" ]] || continue
    local meta
    meta="$(app_meta "${app}" 2>/dev/null || true)"
    bid="${meta%%$'\t'*}"
    ver="${meta#*$'\t'}"
    [[ "${bid}" == "${BUNDLE_ID}" ]] || continue
    if [[ "${ver}" > "${best_ver}" ]] || [[ "${ver}" == "${best_ver}" ]]; then
      best_ver="${ver}"
      best_app="${app}"
    fi
  done
  if [[ -n "${best_app}" ]]; then
    printf '%s\n' "${best_app}"
    return 0
  fi
  return 1
}

SOURCE="$(pick_source_app "${APP_SOURCE:-${1:-}}" || true)"
if [[ -z "${SOURCE}" ]]; then
  echo "[install-applications] HATA: kaynak .app yok."
  echo "  Önce: ./scripts/mac-vitrin-publish-auto.sh"
  echo "  veya: APP_SOURCE='/path/Lertivaint Explorer.app' bash scripts/mac-explorer-install-to-applications.sh"
  exit 3
fi

META="$(app_meta "${SOURCE}")"
SRC_BID="${META%%$'\t'*}"
SRC_VER="${META#*$'\t'}"

echo "=== mac-explorer-install-to-applications ==="
echo "kaynak: ${SOURCE}"
echo "        bundle=${SRC_BID}  version=${SRC_VER}"
echo "hedef:  ${TARGET}"
echo ""

if [[ "${SRC_BID}" == "${LEGACY_BUNDLE_ID}" ]]; then
  echo "HATA: kaynak eski vitrin bundle id (${LEGACY_BUNDLE_ID})."
  echo "  '/Volumes/Lertivaint Explorer' (sayısız) çoğu zaman 0.0.15 — KULLANMAYIN."
  echo "  pack/ kullanın: ${PACK_APP}"
  exit 2
fi
if [[ "${SRC_BID}" != "${BUNDLE_ID}" ]]; then
  echo "HATA: beklenen bundle ${BUNDLE_ID}, bulunan ${SRC_BID}"
  exit 2
fi
if [[ "${SRC_VER}" != "${CARGO_VER}" ]]; then
  echo "UYARI: kaynak ${SRC_VER} ≠ Cargo ${CARGO_VER}"
  if [[ "${ALLOW_VERSION_MISMATCH:-}" != "1" ]]; then
    echo "  Bilerek: ALLOW_VERSION_MISMATCH=1 bash scripts/mac-explorer-install-to-applications.sh"
    exit 2
  fi
fi

if [[ -d "${TARGET}" ]]; then
  OLD_META="$(app_meta "${TARGET}" 2>/dev/null || echo "?	?")"
  OLD_BID="${OLD_META%%$'\t'*}"
  OLD_VER="${OLD_META#*$'\t'}"
  echo "mevcut Applications: bundle=${OLD_BID} version=${OLD_VER}"
  if [[ "${OLD_BID}" == "${LEGACY_BUNDLE_ID}" ]] || [[ "${OLD_VER}" != "${SRC_VER}" ]]; then
    echo "→ eski sürüm siliniyor"
    rm -rf "${TARGET}"
  elif [[ "${OLD_VER}" == "${SRC_VER}" ]] && [[ "${SKIP_IF_SAME:-}" == "1" ]]; then
    echo "SKIP_IF_SAME=1 — zaten ${SRC_VER}"
    exit 0
  else
    rm -rf "${TARGET}"
  fi
fi

ditto "${SOURCE}" "${TARGET}"
xattr -dr com.apple.quarantine "${TARGET}" 2>/dev/null || true

NEW_META="$(app_meta "${TARGET}")"
echo ""
echo "kurulum tamam: ${NEW_META}"
echo "aç: open -a \"Lertivaint Explorer\""
echo "doğrula: bash scripts/mac-explorer-quick-strings.sh \"${TARGET}\""
if [[ -x "${ROOT}/scripts/mac-explorer-reset-shell-state.sh" ]]; then
  echo "tek sekme persist: bash scripts/mac-explorer-reset-shell-state.sh"
fi