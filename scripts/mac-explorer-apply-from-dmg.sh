#!/usr/bin/env bash
# R3 dmg'den Applications'a kurulum (pack/ boşsa — ship-027 derleme hatası sonrası).
# Örnek: bash scripts/mac-explorer-apply-from-dmg.sh dist/Lertivaint_Explorer_0.0.33_unsigned_x86_64.dmg
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[apply-from-dmg] yalnızca macOS"
  exit 1
fi

DMG="${1:-}"
if [[ -z "$DMG" ]]; then
  DMG="$(ls -t dist/Lertivaint_Explorer_*_unsigned_*.dmg 2>/dev/null | head -1 || true)"
fi
if [[ -z "$DMG" || ! -f "$DMG" ]]; then
  echo "[apply-from-dmg] HATA: dmg yolu verin veya dist/*.dmg üretin (mac-r3-cef-pipeline)."
  exit 2
fi
DMG="$(cd "$(dirname "$DMG")" && pwd)/$(basename "$DMG")"

MOUNT="$(hdiutil attach -nobrowse -readonly "$DMG" | awk '/\/Volumes\// {print $3; exit}')"
if [[ -z "$MOUNT" || ! -d "$MOUNT" ]]; then
  echo "[apply-from-dmg] HATA: dmg mount edilemedi: $DMG"
  exit 3
fi
cleanup() {
  hdiutil detach "$MOUNT" -quiet 2>/dev/null || true
}
trap cleanup EXIT

SRC="$MOUNT/Lertivaint Explorer.app"
if [[ ! -d "$SRC" ]]; then
  echo "[apply-from-dmg] HATA: $SRC yok"
  exit 4
fi

osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
pkill -x explorer-desktop 2>/dev/null || true
TARGET="/Applications/Lertivaint Explorer.app"
rm -rf "$TARGET"
ditto "$SRC" "$TARGET"
xattr -dr com.apple.quarantine "$TARGET" 2>/dev/null || true

if [[ -x "${ROOT}/scripts/mac-explorer-reset-shell-state.sh" ]]; then
  bash "${ROOT}/scripts/mac-explorer-reset-shell-state.sh"
fi

VER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$TARGET/Contents/Info.plist")"
echo "[apply-from-dmg] kurulu v${VER} ← $(basename "$DMG")"
open -a "Lertivaint Explorer"