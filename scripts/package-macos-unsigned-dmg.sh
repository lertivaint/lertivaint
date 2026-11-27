#!/usr/bin/env bash
# Local Mac — imzasız .dmg (CI ile aynı paket). macOS only.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[macos-dmg] run on macOS only"
  exit 1
fi

VERSION=$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')
ARCH=$(uname -m)
case "$ARCH" in
  arm64) ARCH_TAG=aarch64 ;;
  x86_64) ARCH_TAG=x86_64 ;;
  *) ARCH_TAG="$ARCH" ;;
esac

BIN="target/release/explorer-desktop"
APP_ROOT="pack/Lertivaint Explorer.app"
rm -rf pack
mkdir -p dist

# Tauri bundle resources path must exist (CEF yoksa staged=false manifest).
bash scripts/stage-macos-cef-for-bundle.sh

# UI değişince gömülü asset’lerin yenilenmesi için build.rs tetikle
touch apps/explorer-desktop/ui/index.html apps/explorer-desktop/ui/product-premium.css apps/explorer-desktop/ui/shell-actions-registry.js apps/explorer-desktop/ui/chrome-toolbar-boot.js apps/explorer-desktop/ui/chrome-overflow-boot.js apps/explorer-desktop/ui/explorer-tab-emergency-boot.js apps/explorer-desktop/ui/shell-chrome.js apps/explorer-desktop/ui/main.js apps/explorer-desktop/ui/permissions.html apps/explorer-desktop/ui/chrome-permissions-page.js apps/explorer-desktop/ui/chrome-permissions-page.css
cargo build --release -p explorer-desktop
rm -f dist/Lertivaint_Explorer_*.dmg 2>/dev/null || true
mkdir -p "$APP_ROOT/Contents/MacOS" "$APP_ROOT/Contents/Resources" dist
cp "$BIN" "$APP_ROOT/Contents/MacOS/explorer-desktop"
chmod +x "$APP_ROOT/Contents/MacOS/explorer-desktop"

CEF_STAGE="$ROOT/dist/macos-beta-cef-resources"
if [[ -f "$CEF_STAGE/cef-bundle-manifest.json" ]]; then
  mkdir -p "$APP_ROOT/Contents/Resources/macos-beta-cef-resources"
  rsync -a "$CEF_STAGE/" "$APP_ROOT/Contents/Resources/macos-beta-cef-resources/"
  echo "[macos-dmg] embedded CEF stage → Contents/Resources/macos-beta-cef-resources"
fi
cat > "$APP_ROOT/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>explorer-desktop</string>
<key>CFBundleIdentifier</key><string>com.lertivaint.explorer</string>
<key>CFBundleName</key><string>Lertivaint Explorer</string>
<key>CFBundleVersion</key><string>${VERSION}</string>
<key>CFBundleShortVersionString</key><string>${VERSION}</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSEnvironment</key>
<dict>
<key>LERTIVAINT_RELEASE_CHANNEL</key><string>beta</string>
</dict>
</dict></plist>
PLIST

DMG="Lertivaint_Explorer_${VERSION}_unsigned_${ARCH_TAG}.dmg"
hdiutil create -volname "Lertivaint Explorer" -srcfolder pack -ov -format UDZO -quiet "dist/${DMG}"
echo "[macos-dmg] ok → dist/${DMG}"

if command -v node >/dev/null 2>&1; then
  node scripts/render-vitrin-home.mjs
fi