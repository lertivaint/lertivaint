#!/usr/bin/env bash
# Mac vitrin: origin/main (varsayılan) → publish → Applications. git pull değil; hard reset.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[ship-027] yalnızca macOS"
  exit 1
fi

BRANCH="${SHIP_BRANCH:-main}"

echo "=== mac-vitrin-ship-027-now ==="
echo "[ship-027] dal: ${BRANCH} (SHIP_BRANCH ile değiştirilir)"

export SHIP_GIT_REF="${BRANCH}"
bash "${ROOT}/scripts/mac-git-sync-main-for-ship.sh"

# Sürüm/dal doğrulaması reset SONRASI (aksi halde eski script EXPECTED_VER ile yeni Cargo çakışır).
VER="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')"
CONF_VER="$(grep -m1 '"version"' apps/explorer-desktop/src-tauri/tauri.conf.json | sed 's/.*"\([0-9.]*\)".*/\1/')"
if [[ "${VER}" != "${CONF_VER}" ]]; then
  echo "[ship-027] HATA: Cargo ${VER} ≠ tauri.conf ${CONF_VER}"
  exit 2
fi
MAIN_CACHE="$(grep -oE 'main\.js\?v=[^"'"'"']+' apps/explorer-desktop/ui/index.html | head -1 | sed 's/main\.js?v=//')"
if [[ -z "${MAIN_CACHE}" ]]; then
  echo "[ship-027] HATA: index.html içinde main.js?v= yok"
  exit 2
fi
if ! grep -q "SHELL_UI_MAIN_CACHE_QUERY.*${MAIN_CACHE}" apps/explorer-desktop/src-tauri/src/lib.rs 2>/dev/null; then
  echo "[ship-027] HATA: lib.rs SHELL_UI_MAIN_CACHE_QUERY ≠ index main.js?v=${MAIN_CACHE}"
  exit 2
fi
if grep -qE '^await ' apps/explorer-desktop/ui/main.js; then
  echo "[ship-027] HATA: main.js üst düzey await (Big Sur kırılır)"
  exit 2
fi
echo "[ship-027] dal ok: v${VER} main.js?v=${MAIN_CACHE}"

if command -v node >/dev/null 2>&1; then
  node "${ROOT}/scripts/render-vitrin-home.mjs"
fi

export MAC_VITRIN_SKIP_MAIN_SYNC=1
if ! bash "${ROOT}/scripts/mac-vitrin-publish-auto.sh"; then
  echo "[ship-027] HATA: publish başarısız — vitrinProductVersion / preflight (yukarıdaki log)"
  exit 3
fi

PACK_VER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${ROOT}/pack/Lertivaint Explorer.app/Contents/Info.plist" 2>/dev/null || echo '?')"
if [[ "${PACK_VER}" != "${VER}" ]]; then
  echo "[ship-027] HATA: pack v${PACK_VER} ≠ kaynak v${VER} — yeniden publish gerekli"
  exit 4
fi

echo ""
echo "[ship-027] yerel kurulum (zorunlu)"
bash "${ROOT}/scripts/mac-explorer-apply-local-build.sh"

echo ""
if ! bash "${ROOT}/scripts/mac-explorer-terminal-selftest.sh"; then
  echo "[ship-027] HATA: selftest — apply-local-build veya publish tekrar"
  exit 5
fi

PLIST="/Applications/Lertivaint Explorer.app/Contents/Info.plist"
FINAL="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${PLIST}" 2>/dev/null || echo '?')"
echo ""
echo "[ship-027] TAMAM — Applications v${FINAL}"
echo "Şerit: Premium · v${VER} · ${MAIN_CACHE}"
echo "+ ile 2. sekme; × görünmeli."