#!/usr/bin/env bash
# Stage CEF subprocess macOS Helper.app bundles (Chromium naming: "<Browser> Helper (GPU).app").
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STAGE="${1:?stage root (e.g. dist/macos-beta-cef-resources)}"
RENDERER_APP_NAME="${LERTIVAINT_CEF_RENDERER_APP_NAME:-Lertivaint Explorer Renderer}"
HELPER_BIN="${STAGE}/bin/cef_subprocess_helper"

if [[ "$(uname -s)" != "Darwin" ]]; then
  exit 0
fi
if [[ ! -x "${HELPER_BIN}" ]]; then
  echo "[cef-helper-app] skip: ${HELPER_BIN} missing"
  exit 0
fi

rm -rf "${STAGE}/Frameworks/Lertivaint Explorer Helper.app" 2>/dev/null || true

stage_one_helper() {
  local suffix="$1"
  local bundle_id="$2"
  local helper_name="${RENDERER_APP_NAME} Helper${suffix}"
  local app="${STAGE}/Frameworks/${helper_name}.app"
  local macos="${app}/Contents/MacOS"
  mkdir -p "${macos}"
  install -m 0755 "${HELPER_BIN}" "${macos}/${helper_name}"

  cat >"${app}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>CFBundleExecutable</key><string>${helper_name}</string>
  <key>CFBundleIdentifier</key><string>${bundle_id}</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleSignature</key><string>????</string>
  <key>CFBundleVersion</key><string>1.0</string>
  <key>LSUIElement</key><true/>
</dict></plist>
EOF
  printf 'APPL????' >"${app}/Contents/PkgInfo"

  local fw_link="${app}/Contents/Frameworks/Chromium Embedded Framework.framework"
  mkdir -p "${app}/Contents/Frameworks"
  if [[ -d "${STAGE}/Frameworks/Chromium Embedded Framework.framework" ]]; then
    rm -f "${fw_link}"
    (
      cd "${app}/Contents/Frameworks"
      ln -sf "../../../Chromium Embedded Framework.framework" "Chromium Embedded Framework.framework"
    )
  fi

  local fw_res="${STAGE}/Frameworks/Chromium Embedded Framework.framework/Resources"
  if [[ -d "${fw_res}" && -f "${fw_res}/icudtl.dat" ]]; then
    mkdir -p "${app}/Contents/Resources"
    cp -R "${fw_res}/." "${app}/Contents/Resources/"
  fi

  echo "[cef-helper-app] ok → ${macos}/${helper_name}"
}

# CEF macOS looks up siblings of the browser .app by this naming pattern.
stage_one_helper "" "com.lertivaint.explorer.cef.helper"
stage_one_helper " (GPU)" "com.lertivaint.explorer.cef.helper.gpu"
stage_one_helper " (Renderer)" "com.lertivaint.explorer.cef.helper.renderer"
stage_one_helper " (Plugin)" "com.lertivaint.explorer.cef.helper.plugin"

PRIMARY="${STAGE}/Frameworks/${RENDERER_APP_NAME} Helper.app/Contents/MacOS/${RENDERER_APP_NAME} Helper"
echo "export LERTIVAINT_CEF_SUBPROCESS_PATH=${PRIMARY}"