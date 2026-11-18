#!/usr/bin/env bash
# Kurulu .app içindeki explorer-renderer — tek satır Navigate IPC (OSR spawn ön kontrol).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=scripts/lib/mac-run-with-timeout.sh
. "${ROOT}/scripts/lib/mac-run-with-timeout.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MAN="${RES}/cef-bundle-manifest.json"
URL="${2:-https://example.com/}"

echo "=== mac-explorer-bundled-renderer-smoke ==="
echo "app: ${APP}"
echo "url: ${URL}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

if [[ ! -f "${MAN}" ]]; then
  echo "HATA: ${MAN} yok"
  exit 1
fi

eval "$(
  node -e "
    const fs = require('fs');
    const res = process.argv[1];
    const m = JSON.parse(fs.readFileSync(res + '/cef-bundle-manifest.json', 'utf8'));
    const join = (rel) => res + '/' + String(rel || '').replace(/^\\//, '');
    const shim = m.shim_dylib_relative ? join(m.shim_dylib_relative) : '';
    const renderer = m.explorer_renderer_relative ? join(m.explorer_renderer_relative) : join('bin/explorer-renderer');
    const cefRoot = res;
    console.log('export LERTIVAINT_MACOS_CEF_STAGE_DIR=' + JSON.stringify(res));
    if (shim) console.log('export LERTIVAINT_CEF_SHIM_PATH=' + JSON.stringify(shim));
    console.log('export LERTIVAINT_CEF_ROOT=' + JSON.stringify(cefRoot));
    console.log('export LERTIVAINT_RENDERER_BIN=' + JSON.stringify(renderer));
    const helper = join(m.subprocess_helper_relative);
    console.log('export LERTIVAINT_CEF_SUBPROCESS_PATH=' + JSON.stringify(helper));
    console.log('export RENDERER_BIN=' + JSON.stringify(renderer));
  " "${RES}"
)"

export LERTIVAINT_PRODUCTION_RENDERER=1
export LERTIVAINT_PAINT_BACKEND=cef-embed
export LERTIVAINT_MACOS_DESKTOP_BETA=1
export LERTIVAINT_MACOS_SEATBELT_RENDERER=0
export LERTIVAINT_OSR_SHM=1

LIB="${RES}/lib"
FW_DIR="${RES}/Frameworks"
if [[ -d "${LIB}" ]]; then
  export DYLD_LIBRARY_PATH="${LIB}${DYLD_LIBRARY_PATH:+:${DYLD_LIBRARY_PATH}}"
fi
if [[ -d "${FW_DIR}" ]]; then
  export DYLD_FRAMEWORK_PATH="${FW_DIR}${DYLD_FRAMEWORK_PATH:+:${DYLD_FRAMEWORK_PATH}}"
fi

if [[ ! -x "${RENDERER_BIN}" ]]; then
  echo "HATA: explorer-renderer yok veya çalıştırılamıyor: ${RENDERER_BIN}"
  exit 2
fi

NAV_LINE="$(
  node -e "
    const url = process.argv[1];
    console.log(JSON.stringify({
      version: 1,
      from: 'browser',
      payload: { type: 'navigate', tab_id: 1, url },
    }));
  " "${URL}"
)"

echo "renderer: ${RENDERER_BIN}"
echo "IPC navigate → (timeout 25s)"

set +e
OUT="$(printf '%s\n' "${NAV_LINE}" | mac_run_with_timeout 25 "${RENDERER_BIN}" 2>&1)"
RC=$?
set -e

echo "${OUT}" | tail -n 5

if echo "${OUT}" | grep -q navigation_committed; then
  echo "OK: navigation_committed"
  exit 0
fi

echo "HATA: navigation_committed yok (rc=${RC})"
echo "  seatbelt kapalı mı: LERTIVAINT_MACOS_SEATBELT_RENDERER=0"
echo "  Explorer Inspector: await window.__TAURI__.core.invoke('shell_engine_status')"
exit 3