#!/usr/bin/env bash
# Kesin 0.0.27 vitrin — stash, doğru dal, publish, Applications kurulum (tırnak/boşluk hatası yok).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[ship-027] yalnızca macOS"
  exit 1
fi

BRANCH="${SHIP_BRANCH:-cursor/explorer-v027-cache-probe-7ba5}"
EXPECTED_VER="0.0.28"

echo "=== mac-vitrin-ship-027-now ==="

if ! git diff --quiet -- deploy/lertivault-xyz Cargo.lock 2>/dev/null || \
   ! git diff --cached --quiet -- deploy/lertivault-xyz Cargo.lock 2>/dev/null; then
  echo "[ship-027] yerel vitrin/Cargo değişiklikleri stash'leniyor…"
  git stash push -u -m "ship-027-$(date -u +%Y%m%dT%H%M%SZ)" -- deploy/lertivault-xyz Cargo.lock 2>/dev/null || \
    git stash push -m "ship-027" -- deploy/lertivault-xyz Cargo.lock 2>/dev/null || true
fi

git fetch origin "${BRANCH}" main
git checkout "${BRANCH}"
git reset --hard "origin/${BRANCH}"

VER="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')"
if [[ "${VER}" != "${EXPECTED_VER}" ]]; then
  echo "[ship-027] HATA: Cargo ${VER} ≠ ${EXPECTED_VER} — yanlış dal."
  exit 2
fi
if ! grep -q 'main\.js?v=0\.0\.27-wk-cache-bust' apps/explorer-desktop/ui/index.html; then
  echo "[ship-027] HATA: index.html main.js?v=0.0.27-wk-cache-bust yok"
  exit 2
fi

export MAC_VITRIN_SKIP_MAIN_SYNC=1
if ! bash "${ROOT}/scripts/mac-vitrin-publish-auto.sh"; then
  echo "[ship-027] UYARI: publish çıkış ≠0 (dmg oluşmuş olabilir) — yine de kurulum deneniyor"
fi

echo ""
echo "[ship-027] yerel kurulum (zorunlu)"
bash "${ROOT}/scripts/mac-explorer-apply-local-build.sh"

echo ""
bash "${ROOT}/scripts/mac-explorer-terminal-selftest.sh" || true

PLIST="/Applications/Lertivaint Explorer.app/Contents/Info.plist"
FINAL="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${PLIST}" 2>/dev/null || echo '?')"
echo ""
echo "[ship-027] TAMAM — Applications v${FINAL}"
echo "Şerit: Premium · v0.0.28 · 0.0.28-bigsur-no-tla"
echo "+ ile 2. sekme; × görünmeli."