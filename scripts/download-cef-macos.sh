#!/usr/bin/env bash
# R3 — CEF Standard distribution indir (macOS arm64 veya x86_64). Git'e eklenmez.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

PIN="${LERTIVAINT_CEF_PIN:-131.3.5+g4c0a8c+chromium-131.0.6778.264}"
DEST="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"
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

ENC_PIN="$(python3 -c "import urllib.parse,sys; print(urllib.parse.quote(sys.argv[1], safe=''))" "$PIN")"
ARCHIVE="cef_binary_${PIN}_${PLATFORM}.tar.bz2"
URL="https://cef-builds.spotifycdn.com/${ARCHIVE}"
# Spotify CDN bazen + ile yayımlar; quote başarısızsa düz dene
ALT_URL="https://cef-builds.spotifycdn.com/cef_binary_${ENC_PIN}_${PLATFORM}.tar.bz2"

TMP="${TMPDIR:-/tmp}/lertivaint-cef-$$"
mkdir -p "$TMP" "$(dirname "$DEST")"

echo "[download-cef] pin=$PIN platform=$PLATFORM"
echo "[download-cef] hedef: $DEST"

if curl -fL --retry 3 --connect-timeout 30 -o "$TMP/archive.tar.bz2" "$URL" 2>/dev/null; then
  :
elif curl -fL --retry 3 --connect-timeout 30 -o "$TMP/archive.tar.bz2" "$ALT_URL"; then
  :
else
  echo "[download-cef] indirme başarısız. Manuel: https://cef-builds.spotifycdn.com/index.html"
  echo "  Dosya: $ARCHIVE"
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
echo "[download-cef] OK → $DEST"