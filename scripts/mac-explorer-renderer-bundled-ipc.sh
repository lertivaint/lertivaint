#!/usr/bin/env bash
# Kurulu .app stage — tek satır Navigate IPC (zsh heredoc yerine launcher ile).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MAN="${RES}/cef-bundle-manifest.json"
URL="${2:-https://example.com/}"
LAUNCH="${RES}/bin/explorer-renderer"
BIN="${RES}/bin/explorer-renderer-bin"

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
  " "${RES}"
)"

NAV="$(node -e "console.log(JSON.stringify({version:1,from:'browser',payload:{type:'navigate',tab_id:1,url:process.argv[1]}}))" "${URL}")"

echo "[bundled-ipc] launcher: ${LAUNCH}"
echo "[bundled-ipc] subprocess: ${LERTIVAINT_CEF_SUBPROCESS_PATH}"
echo "[bundled-ipc] url: ${URL}"
printf '%s\n' "${NAV}" | env \
  LERTIVAINT_CEF_ROOT="${RES}" \
  LERTIVAINT_MACOS_CEF_STAGE_DIR="${RES}" \
  LERTIVAINT_CEF_SHIM_PATH="${LERTIVAINT_CEF_SHIM_PATH}" \
  LERTIVAINT_CEF_SUBPROCESS_PATH="${LERTIVAINT_CEF_SUBPROCESS_PATH}" \
  LERTIVAINT_PAINT_BACKEND=cef-embed \
  LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE=1 \
  LERTIVAINT_MACOS_SEATBELT_RENDERER=0 \
  LERTIVAINT_SANDBOX_ENFORCE=0 \
  LERTIVAINT_OSR_SHM=1 \
  DYLD_FRAMEWORK_PATH="${RES}/Frameworks" \
  DYLD_LIBRARY_PATH="${RES}/lib" \
  bash "${LAUNCH}"