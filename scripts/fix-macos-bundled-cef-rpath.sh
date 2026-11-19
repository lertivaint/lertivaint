#!/usr/bin/env bash
# Gömülü stage: liblertiva_cef_osr.dylib + cef_subprocess_helper → ../Frameworks/CEF
set -euo pipefail
STAGE="${1:?stage root (e.g. dist/macos-beta-cef-resources)}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  exit 0
fi

DYLIB_FW="@loader_path/../Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework"
BIN_FW="@executable_path/../Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework"
DYLIB_FW_FALLBACK="@executable_path/../Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework"
DYLIB_RPATH="@loader_path/../Frameworks"
BIN_RPATH="@executable_path/../Frameworks"
CEF_DEP_RE='Chromium Embedded Framework\.framework/Chromium Embedded Framework'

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
  install_name_tool -add_rpath "${BIN_RPATH}" "$f" 2>/dev/null || true

  while IFS= read -r old; do
    [[ -z "$old" ]] && continue
    [[ "$old" == "$fw_id" ]] && continue
    if install_name_tool -change "$old" "$fw_id" "$f" 2>/dev/null; then
      echo "[cef-rpath] $(basename "$f") ${old} → ${fw_id}"
    else
      echo "[cef-rpath] $(basename "$f") change skip (old=${old})"
    fi
  done < <(otool -L "$f" | awk -v re="${CEF_DEP_RE}" '$0 ~ re {print $1}')

  if [[ "$(basename "$f")" == "liblertiva_cef_osr.dylib" ]]; then
    if ! otool -L "$f" 2>/dev/null | awk -v re="${CEF_DEP_RE}" \
      '$0 ~ re && ($1 ~ /@loader_path/ || $1 ~ /@executable_path/) { ok=1 } END { exit ok ? 0 : 1 }'; then
      while IFS= read -r old; do
        [[ -z "$old" ]] && continue
        [[ "$old" == "$DYLIB_FW_FALLBACK" ]] && continue
        install_name_tool -change "$old" "$DYLIB_FW_FALLBACK" "$f" 2>/dev/null || true
      done < <(otool -L "$f" | awk -v re="${CEF_DEP_RE}" '$0 ~ re {print $1}')
      echo "[cef-rpath] $(basename "$f") fallback → @executable_path (bin/ loader → Frameworks/ ok)"
    fi
    install_name_tool -id "@rpath/liblertiva_cef_osr.dylib" "$f" 2>/dev/null || true
  fi
}

fix_binary "${STAGE}/lib/liblertiva_cef_osr.dylib" "$DYLIB_FW" "$DYLIB_RPATH"
fix_binary "${STAGE}/bin/cef_subprocess_helper" "$BIN_FW" "$BIN_RPATH"

while IFS= read -r helper_exe; do
  fix_binary "${helper_exe}" "$BIN_FW" "$BIN_RPATH"
  install_name_tool -add_rpath "@executable_path/../../../../Frameworks" "${helper_exe}" 2>/dev/null || true
done < <(find "${STAGE}/Frameworks" -path '*.app/Contents/MacOS/*' -type f 2>/dev/null || true)

for bin in "${STAGE}/bin/explorer-renderer-bin" "${STAGE}/bin/explorer-renderer"; do
  if [[ -f "$bin" ]]; then
    install_name_tool -add_rpath "${BIN_RPATH}" "$bin" 2>/dev/null || true
  fi
done
RENDERER_APP="${STAGE}/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer"
if [[ -f "${RENDERER_APP}" ]]; then
  install_name_tool -add_rpath "@executable_path/../../../../Frameworks" "${RENDERER_APP}" 2>/dev/null || true
  install_name_tool -add_rpath "${BIN_RPATH}" "${RENDERER_APP}" 2>/dev/null || true
fi

SHIM="${STAGE}/lib/liblertiva_cef_osr.dylib"
if [[ -f "$SHIM" ]]; then
  if ! otool -L "$SHIM" 2>/dev/null | grep -q "Chromium Embedded Framework"; then
    echo "[cef-rpath] ok shim runtime load (no link-time CEF dep)"
  elif otool -L "$SHIM" | awk -v re="${CEF_DEP_RE}" \
    '$0 ~ re && ($1 ~ /@loader_path/ || $1 ~ /@executable_path/) { ok=1 } END { exit ok ? 0 : 1 }'; then
    echo "[cef-rpath] ok shim CEF dep (bundled layout)"
  else
    echo "[cef-rpath] UYARI: shim CEF dep absolute path — Explorer çalışabilir ama stage dışı kırılgan"
  fi
fi