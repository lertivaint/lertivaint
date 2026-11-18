#!/usr/bin/env bash
# Gömülü stage: liblertiva_cef_osr.dylib + cef_subprocess_helper → @loader_path/../Frameworks
set -euo pipefail
STAGE="${1:?stage root (e.g. dist/macos-beta-cef-resources)}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  exit 0
fi

DYLIB_FW="@loader_path/../Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework"
BIN_FW="@executable_path/../Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework"
DYLIB_RPATH="@loader_path/../Frameworks"
BIN_RPATH="@executable_path/../Frameworks"

fix_binary() {
  local f="$1"
  local fw_id="$2"
  local rpath="$3"
  if [[ ! -f "$f" ]]; then
    return 0
  fi
  if ! otool -L "$f" 2>/dev/null | grep -q "Chromium Embedded Framework"; then
    return 0
  fi
  install_name_tool -add_rpath "$rpath" "$f" 2>/dev/null || true
  local old
  old="$(otool -L "$f" | awk '/Chromium Embedded Framework\.framework\/Chromium Embedded Framework/{print $1; exit}')"
  if [[ -n "$old" && "$old" != "$fw_id" ]]; then
    install_name_tool -change "$old" "$fw_id" "$f"
    echo "[cef-rpath] $(basename "$f") → $fw_id"
  elif [[ -n "$old" && "$old" == "$fw_id" ]]; then
    echo "[cef-rpath] $(basename "$f") ok ($fw_id)"
  fi
  local shim_id
  shim_id="$(otool -D "$f" 2>/dev/null | tail -1 || true)"
  if [[ "$(basename "$f")" == "liblertiva_cef_osr.dylib" && "$shim_id" != *"/liblertiva_cef_osr.dylib" ]]; then
    install_name_tool -id "@rpath/liblertiva_cef_osr.dylib" "$f" 2>/dev/null || true
  fi
}

fix_binary "${STAGE}/lib/liblertiva_cef_osr.dylib" "$DYLIB_FW" "$DYLIB_RPATH"
fix_binary "${STAGE}/bin/cef_subprocess_helper" "$BIN_FW" "$BIN_RPATH"

SHIM="${STAGE}/lib/liblertiva_cef_osr.dylib"
if [[ -f "$SHIM" ]]; then
  if ! otool -L "$SHIM" | grep -q "@loader_path/../Frameworks/Chromium"; then
    echo "[cef-rpath] HATA: shim CEF dep hâlâ @loader_path değil — install_name_tool başarısız?"
    exit 1
  fi
fi