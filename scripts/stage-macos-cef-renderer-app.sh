#!/usr/bin/env bash
# CEF browser süreci macOS .app içinde (NSBundle → icudtl.dat).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STAGE="${1:?stage root (e.g. dist/macos-beta-cef-resources)}"
RENDERER_NAME="${LERTIVAINT_CEF_RENDERER_APP_NAME:-Lertivaint Explorer Renderer}"
RENDERER_BIN="${STAGE}/bin/explorer-renderer-bin"

if [[ "$(uname -s)" != "Darwin" ]]; then
  exit 0
fi
if [[ ! -x "${RENDERER_BIN}" ]]; then
  echo "[cef-renderer-app] skip: ${RENDERER_BIN} missing"
  exit 0
fi

APP="${STAGE}/Frameworks/${RENDERER_NAME}.app"
MACOS="${APP}/Contents/MacOS"
mkdir -p "${MACOS}"
install -m 0755 "${RENDERER_BIN}" "${MACOS}/${RENDERER_NAME}"

cat >"${APP}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>${RENDERER_NAME}</string>
  <key>CFBundleIdentifier</key><string>com.lertivaint.explorer.cef.renderer</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleSignature</key><string>????</string>
  <key>CFBundleVersion</key><string>1.0</string>
  <key>LSUIElement</key><true/>
</dict></plist>
EOF
printf 'APPL????' >"${APP}/Contents/PkgInfo"

FW_LINK="${APP}/Contents/Frameworks/Chromium Embedded Framework.framework"
mkdir -p "${APP}/Contents/Frameworks"
if [[ -d "${STAGE}/Frameworks/Chromium Embedded Framework.framework" ]]; then
  # Relative only — absolute dist/ paths break after copy to /Applications.
  rm -f "${FW_LINK}"
  (
    cd "${APP}/Contents/Frameworks"
    ln -sf "../../../Chromium Embedded Framework.framework" "Chromium Embedded Framework.framework"
  )
  echo "[cef-renderer-app] Frameworks symlink (relative) → ${FW_LINK}"
fi

FW_RES="${STAGE}/Frameworks/Chromium Embedded Framework.framework/Resources"
if [[ -d "${FW_RES}" && -f "${FW_RES}/icudtl.dat" ]]; then
  mkdir -p "${APP}/Contents/Resources"
  cp -R "${FW_RES}/." "${APP}/Contents/Resources/"
  echo "[cef-renderer-app] Resources (icudtl.dat) → ${APP}/Contents/Resources"
elif [[ -f "${STAGE}/Resources/icudtl.dat" ]]; then
  mkdir -p "${APP}/Contents/Resources"
  cp -R "${STAGE}/Resources/." "${APP}/Contents/Resources/"
  echo "[cef-renderer-app] Resources (stage) → ${APP}/Contents/Resources"
else
  echo "[cef-renderer-app] UYARI: icudtl.dat yok — ICU hatası beklenir"
fi

echo "[cef-renderer-app] ok → ${MACOS}/${RENDERER_NAME}"