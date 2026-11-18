#!/usr/bin/env bash
# Stage CEF subprocess as macOS Helper.app (CEF redistrib layout).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STAGE="${1:?stage root (e.g. dist/macos-beta-cef-resources)}"
HELPER_NAME="${LERTIVAINT_CEF_HELPER_NAME:-Lertivaint Explorer Helper}"
HELPER_BIN="${STAGE}/bin/cef_subprocess_helper"

if [[ "$(uname -s)" != "Darwin" ]]; then
  exit 0
fi
if [[ ! -x "${HELPER_BIN}" ]]; then
  echo "[cef-helper-app] skip: ${HELPER_BIN} missing"
  exit 0
fi

APP="${STAGE}/Frameworks/${HELPER_NAME}.app"
MACOS="${APP}/Contents/MacOS"
mkdir -p "${MACOS}"
install -m 0755 "${HELPER_BIN}" "${MACOS}/${HELPER_NAME}"

cat >"${APP}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>${HELPER_NAME}</string>
  <key>CFBundleIdentifier</key><string>com.lertivaint.explorer.cef.helper</string>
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
  CEF_FW_ABS="$(cd "${STAGE}/Frameworks" && pwd)/Chromium Embedded Framework.framework"
  ln -sf "${CEF_FW_ABS}" "${FW_LINK}"
  echo "[cef-helper-app] Frameworks symlink → ${FW_LINK}"
fi

FW_RES="${STAGE}/Frameworks/Chromium Embedded Framework.framework/Resources"
if [[ -d "${FW_RES}" && -f "${FW_RES}/icudtl.dat" ]]; then
  mkdir -p "${APP}/Contents/Resources"
  cp -R "${FW_RES}/." "${APP}/Contents/Resources/"
  echo "[cef-helper-app] Resources (icudtl.dat) → ${APP}/Contents/Resources"
fi

echo "[cef-helper-app] ok → ${APP}/Contents/MacOS/${HELPER_NAME}"
echo "export LERTIVAINT_CEF_SUBPROCESS_PATH=${MACOS}/${HELPER_NAME}"