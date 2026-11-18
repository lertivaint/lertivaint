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

# Volume adında boşluk var (Lertivaint Explorer) — awk $3 yalnızca /Volumes/Lertivaint verir.
MOUNT=""
ATTACH_PLIST="$(mktemp -t lertivaint-dmg.XXXXXX)"
if hdiutil attach -nobrowse -readonly -plist "$DMG" -o "$ATTACH_PLIST" 2>/dev/null; then
  ENTITY_COUNT="$(/usr/libexec/PlistBuddy -c 'Print :system-entities' "$ATTACH_PLIST" 2>/dev/null | grep -c 'Dict' || echo 0)"
  for ((i = 0; i < ENTITY_COUNT; i++)); do
  MP="$(/usr/libexec/PlistBuddy -c "Print :system-entities:${i}:mount-point" "$ATTACH_PLIST" 2>/dev/null || true)"
    if [[ -n "$MP" && -d "$MP" ]]; then
      MOUNT="$MP"
      break
    fi
  done
  rm -f "$ATTACH_PLIST"
fi
if [[ -z "$MOUNT" ]]; then
  MOUNT="$(hdiutil attach -nobrowse -readonly "$DMG" 2>&1 | sed -n 's/.*[[:space:]]\(\/Volumes\/.*\)$/\1/p' | head -1)"
fi
if [[ -z "$MOUNT" || ! -d "$MOUNT" ]]; then
  echo "[apply-from-dmg] HATA: dmg mount edilemedi: $DMG"
  echo "  ls -lh \"$(dirname "$DMG")\"/$(basename "$DMG")"
  echo "  hdiutil verify \"$(basename "$DMG")\"   # bu dizinde"
  exit 3
fi
echo "[apply-from-dmg] mount: $MOUNT"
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