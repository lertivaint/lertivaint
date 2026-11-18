#!/usr/bin/env bash
# Gömülü .app stage — explorer-renderer env (Tauri child DYLD/env strip önlemi).
# CEF ICU: exec Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer
set -euo pipefail
STAGE_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
MAN="${STAGE_ROOT}/cef-bundle-manifest.json"
RENDERER_APP_NAME="${LERTIVAINT_CEF_RENDERER_APP_NAME:-Lertivaint Explorer Renderer}"
BIN="${STAGE_ROOT}/Frameworks/${RENDERER_APP_NAME}.app/Contents/MacOS/${RENDERER_APP_NAME}"
FALLBACK_BIN="${STAGE_ROOT}/bin/explorer-renderer-bin"

export LERTIVAINT_MACOS_CEF_STAGE_DIR="${STAGE_ROOT}"
export LERTIVAINT_CEF_ROOT="${STAGE_ROOT}"
export LERTIVAINT_CEF_SHIM_PATH="${STAGE_ROOT}/lib/liblertiva_cef_osr.dylib"
if [[ -f "${MAN}" ]]; then
  BUNDLE_EXEC="$(node -e "
    const fs = require('fs');
    const m = JSON.parse(fs.readFileSync(process.argv[1], 'utf8'));
    const rel = m.explorer_renderer_bundle_relative;
    if (!rel) process.exit(0);
    console.log(process.argv[2] + '/' + String(rel).replace(/^\\//, ''));
  " "${MAN}" "${STAGE_ROOT}")"
  if [[ -n "${BUNDLE_EXEC:-}" && -x "${BUNDLE_EXEC}" ]]; then
    BIN="${BUNDLE_EXEC}"
  fi
fi
if [[ ! -x "${BIN}" ]]; then
  BIN="${FALLBACK_BIN}"
fi
RENDERER_APP_BUNDLE="${STAGE_ROOT}/Frameworks/${RENDERER_APP_NAME}.app"
if [[ -d "${RENDERER_APP_BUNDLE}/Contents/Resources" && -f "${RENDERER_APP_BUNDLE}/Contents/Resources/icudtl.dat" ]]; then
  export LERTIVAINT_CEF_MAIN_BUNDLE_PATH="${RENDERER_APP_BUNDLE}"
fi
export LERTIVAINT_RENDERER_BIN="${BIN}"
export LERTIVAINT_PRODUCTION_RENDERER=1
export LERTIVAINT_PAINT_BACKEND=cef-embed
export LERTIVAINT_MACOS_DESKTOP_BETA=1
export LERTIVAINT_MACOS_SEATBELT_RENDERER=0
export LERTIVAINT_SANDBOX_ENFORCE=0
export LERTIVAINT_OSR_SHM=1
export LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE=1
export LERTIVAINT_CEF_OSR_TIMEOUT_MS="${LERTIVAINT_CEF_OSR_TIMEOUT_MS:-90000}"
# Intel Big Sur embedded: CPU BGRA önizleme (Metal R3 child'ta gerekmez).
export LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE=0
export LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE=0
export LERTIVAINT_OSR_GPU=0
export DYLD_FRAMEWORK_PATH="${STAGE_ROOT}/Frameworks${DYLD_FRAMEWORK_PATH:+:${DYLD_FRAMEWORK_PATH}}"
export DYLD_LIBRARY_PATH="${STAGE_ROOT}/lib${DYLD_LIBRARY_PATH:+:${DYLD_LIBRARY_PATH}}"

SUBPROCESS="${STAGE_ROOT}/Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper"
if [[ -f "${MAN}" ]]; then
  SUBPROCESS="$(node -e "
    const fs = require('fs');
    const m = JSON.parse(fs.readFileSync(process.argv[1], 'utf8'));
  const root = process.argv[2];
    const rel = m.subprocess_helper_relative || 'bin/cef_subprocess_helper';
    console.log(root + '/' + rel.replace(/^\\//, ''));
  " "${MAN}" "${STAGE_ROOT}")"
fi
if [[ ! -x "${SUBPROCESS}" ]]; then
  SUBPROCESS="${STAGE_ROOT}/bin/cef_subprocess_helper"
fi
export LERTIVAINT_CEF_SUBPROCESS_PATH="${SUBPROCESS}"

if [[ ! -x "${BIN}" ]]; then
  echo "explorer-renderer-bundled-launch: missing renderer binary (app or ${FALLBACK_BIN})" >&2
  exit 127
fi

cd "${STAGE_ROOT}"
exec "${BIN}" "$@"