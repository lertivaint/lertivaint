#!/usr/bin/env bash
# CI + vitrin: imzasız .dmg (CEF gömülü değil; rust-matrix ile aynı minimal paket).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

VERSION="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')"
ARCH="$(uname -m)"
case "$ARCH" in
  arm64) ARCH_TAG=aarch64 ;;
  x86_64) ARCH_TAG=x86_64 ;;
  *) ARCH_TAG="$ARCH" ;;
esac

cargo build --release -p explorer-desktop
mkdir -p dist pack
BIN="target/release/explorer-desktop"
APP_ROOT="pack/Lertivaint Explorer.app"
mkdir -p "$APP_ROOT/Contents/MacOS" "$APP_ROOT/Contents/Resources"
cp "$BIN" "$APP_ROOT/Contents/MacOS/explorer-desktop"
chmod +x "$APP_ROOT/Contents/MacOS/explorer-desktop"
printf '%s\n' \
  '<?xml version="1.0" encoding="UTF-8"?>' \
  '<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">' \
  '<plist version="1.0"><dict>' \
  '<key>CFBundleExecutable</key><string>explorer-desktop</string>' \
  '<key>CFBundleIdentifier</key><string>xyz.lertivault.explorer.dev</string>' \
  '<key>CFBundleName</key><string>Lertivaint Explorer</string>' \
  '<key>CFBundleVersion</key><string>'"$VERSION"'</string>' \
  '<key>CFBundleShortVersionString</key><string>'"$VERSION"'</string>' \
  '<key>CFBundlePackageType</key><string>APPL</string>' \
  '</dict></plist>' > "$APP_ROOT/Contents/Info.plist"
DMG="Lertivaint_Explorer_${VERSION}_unsigned_${ARCH_TAG}.dmg"
hdiutil create -volname "Lertivaint Explorer" -srcfolder pack -ov -format UDZO -quiet "dist/${DMG}"
echo "[package-vitrin-macos-dmg] ok → dist/${DMG}"