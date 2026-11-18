#!/usr/bin/env bash
# R3 — CEF Standard distribution indir (macOS arm64 veya x86_64). Git'e eklenmez.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

DEST="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"
case "${DEST}" in
  *".app/"*|*"macos-beta-cef-resources"*|*/Applications/*)
    echo "[download-cef] HATA: hedef .app/stage olamaz: ${DEST}"
    echo "  Kurulum testi için: unset LERTIVAINT_CEF_ROOT"
    echo "  Geliştirici kökü: ${ROOT}/third_party/cef"
    exit 1
    ;;
esac
ARCH="$(uname -m)"
case "$ARCH" in
  arm64) PLATFORM=macosarm64 ;;
  x86_64) PLATFORM=macosx64 ;;
  *)
    echo "[download-cef] desteklenmeyen arch: $ARCH"
    exit 1
    ;;
esac

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[download-cef] yalnızca macOS"
  exit 1
fi

TMP="${TMPDIR:-/tmp}/lertivaint-cef-$$"
mkdir -p "$TMP" "$(dirname "$DEST")"

# Pin + dosya adı Spotify index.json ile doğrulanır; CDN URL'de + → %2B zorunlu.
eval "$(node "$ROOT/scripts/resolve-cef-macos-download.mjs" --platform "$PLATFORM" --shell)"
PIN="$LERTIVAINT_CEF_PIN"
ARCHIVE="$LERTIVAINT_CEF_ARCHIVE"
URL="$LERTIVAINT_CEF_URL"
export LERTIVAINT_CEF_PIN="$PIN"

echo "[download-cef] pin=$PIN platform=$PLATFORM"
echo "[download-cef] arşiv=$ARCHIVE"
echo "[download-cef] hedef: $DEST"

if ! curl -fL --retry 3 --connect-timeout 30 -o "$TMP/archive.tar.bz2" "$URL"; then
  echo "[download-cef] indirme başarısız. Manuel: https://cef-builds.spotifycdn.com/index.html"
  echo "  Dosya: $ARCHIVE"
  echo "  İpucu: LERTIVAINT_CEF_PIN=auto (en güncel stable) veya matrix'teki pin"
  exit 1
fi

rm -rf "$DEST"
mkdir -p "$DEST"
tar -xjf "$TMP/archive.tar.bz2" -C "$TMP"
EXTRACTED="$(find "$TMP" -maxdepth 1 -type d -name 'cef_binary_*' | head -1)"
if [[ -z "$EXTRACTED" ]]; then
  echo "[download-cef] extract klasörü bulunamadı"
  exit 1
fi
shopt -s dotglob
mv "$EXTRACTED"/* "$DEST/"
rm -rf "$TMP"

export LERTIVAINT_CEF_ROOT="$DEST"
node scripts/verify-cef.mjs
node scripts/verify-cef-capi-headers.mjs
echo "[download-cef] OK → $DEST"