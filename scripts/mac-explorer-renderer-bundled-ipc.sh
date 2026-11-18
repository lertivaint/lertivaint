#!/usr/bin/env bash
# Kurulu .app stage — tek satır Navigate IPC (zsh heredoc yerine launcher ile).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MAN="${RES}/cef-bundle-manifest.json"
URL="${2:-https://example.com/}"
LAUNCH="${RES}/bin/explorer-renderer"
RENDERER_EXEC="${RES}/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer"
RENDERER_APP="${RES}/Frameworks/Lertivaint Explorer Renderer.app"

if [[ ! -f "${MAN}" ]]; then
  echo "HATA: ${MAN} yok"
  exit 2
fi

if [[ ! -x "${LAUNCH}" ]]; then
  echo "HATA: ${LAUNCH} yok"
  exit 2
fi

eval "$(
  node -e "
    const fs = require('fs');
    const res = process.argv[1];
    const m = JSON.parse(fs.readFileSync(res + '/cef-bundle-manifest.json', 'utf8'));
    const join = (rel) => res + '/' + String(rel || '').replace(/^\\//, '');
    const shim = m.shim_dylib_relative ? join(m.shim_dylib_relative) : join('lib/liblertiva_cef_osr.dylib');
    const helper = join(m.subprocess_helper_relative || 'bin/cef_subprocess_helper');
    console.log('export LERTIVAINT_CEF_SHIM_PATH=' + JSON.stringify(shim));
    console.log('export LERTIVAINT_CEF_SUBPROCESS_PATH=' + JSON.stringify(helper));
    const bundleExec = m.explorer_renderer_bundle_relative
      ? join(m.explorer_renderer_bundle_relative)
      : join('Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer');
    console.log('export RENDERER_EXEC=' + JSON.stringify(bundleExec));
  " "${RES}"
)"

if [[ -x "${RENDERER_EXEC:-}" ]]; then
  :
elif [[ -x "${RES}/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer" ]]; then
  RENDERER_EXEC="${RES}/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer"
fi
if [[ -f "${RENDERER_APP}/Contents/Resources/icudtl.dat" ]]; then
  export LERTIVAINT_CEF_MAIN_BUNDLE_PATH="${RENDERER_APP}"
fi

NAV="$(node -e "console.log(JSON.stringify({version:1,from:'browser',payload:{type:'navigate',tab_id:1,url:process.argv[1]}}))" "${URL}")"

TARGET="${RENDERER_EXEC:-${LAUNCH}}"
USE_LAUNCHER=0
if [[ "${TARGET}" == "${LAUNCH}" ]] || [[ ! -x "${TARGET}" ]]; then
  TARGET="${LAUNCH}"
  USE_LAUNCHER=1
fi
echo "[bundled-ipc] renderer: ${TARGET}"
echo "[bundled-ipc] subprocess: ${LERTIVAINT_CEF_SUBPROCESS_PATH}"
echo "[bundled-ipc] main_bundle: ${LERTIVAINT_CEF_MAIN_BUNDLE_PATH:-"(auto)"}"
echo "[bundled-ipc] url: ${URL}"
RUN=(env
  LERTIVAINT_CEF_ROOT="${RES}"
  LERTIVAINT_MACOS_CEF_STAGE_DIR="${RES}"
  LERTIVAINT_CEF_SHIM_PATH="${LERTIVAINT_CEF_SHIM_PATH}"
  LERTIVAINT_CEF_SUBPROCESS_PATH="${LERTIVAINT_CEF_SUBPROCESS_PATH}"
  LERTIVAINT_CEF_MAIN_BUNDLE_PATH="${LERTIVAINT_CEF_MAIN_BUNDLE_PATH:-}"
  LERTIVAINT_PAINT_BACKEND=cef-embed
  LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE=1
  LERTIVAINT_MACOS_SEATBELT_RENDERER=0
  LERTIVAINT_SANDBOX_ENFORCE=0
  LERTIVAINT_OSR_SHM=1
  DYLD_FRAMEWORK_PATH="${RES}/Frameworks"
  DYLD_LIBRARY_PATH="${RES}/lib"
)
if [[ "${USE_LAUNCHER}" -eq 1 ]]; then
  printf '%s\n' "${NAV}" | "${RUN[@]}" bash "${LAUNCH}"
else
  printf '%s\n' "${NAV}" | "${RUN[@]}" "${TARGET}"
fi