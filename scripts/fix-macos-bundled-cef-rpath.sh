#!/usr/bin/env bash
# Gömülü stage: liblertiva_cef_osr.dylib + cef_subprocess_helper → @loader_path/../Frameworks
set -euo pipefail
STAGE="${1:?stage root (e.g. dist/macos-beta-cef-resources)}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  exit 0
fi

FW_ID="@rpath/Chromium Embedded Framework.framework/Chromium Embedded Framework"
RPATH="@loader_path/../Frameworks"

fix_one() {
  local f="$1"
  if [[ ! -f "$f" ]]; then
    return 0
  fi
  if ! otool -L "$f" 2>/dev/null | grep -q "Chromium Embedded Framework"; then
    return 0
  fi
  install_name_tool -add_rpath "$RPATH" "$f" 2>/dev/null || true
  local old
  old="$(otool -L "$f" | awk '/Chromium Embedded Framework\.framework\/Chromium Embedded Framework/{print $1; exit}')"
  if [[ -n "$old" && "$old" != "$FW_ID" ]]; then
    install_name_tool -change "$old" "$FW_ID" "$f"
    echo "[cef-rpath] $(basename "$f") → $FW_ID"
  fi
}

fix_one "${STAGE}/lib/liblertiva_cef_osr.dylib"
fix_one "${STAGE}/bin/cef_subprocess_helper"