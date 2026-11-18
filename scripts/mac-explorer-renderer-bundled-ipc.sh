#!/usr/bin/env bash
# Kurulu .app stage — tek satır Navigate IPC (zsh heredoc yerine launcher ile).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
URL="${2:-https://example.com/}"
LAUNCH="${RES}/bin/explorer-renderer"
BIN="${RES}/bin/explorer-renderer-bin"

if [[ ! -x "${LAUNCH}" ]]; then
  echo "HATA: ${LAUNCH} yok"
  exit 2
fi

NAV="$(node -e "console.log(JSON.stringify({version:1,from:'browser',payload:{type:'navigate',tab_id:1,url:process.argv[1]}}))" "${URL}")"

echo "[bundled-ipc] launcher: ${LAUNCH}"
echo "[bundled-ipc] url: ${URL}"
printf '%s\n' "${NAV}" | env \
  LERTIVAINT_CEF_ROOT="${RES}" \
  LERTIVAINT_MACOS_CEF_STAGE_DIR="${RES}" \
  LERTIVAINT_CEF_SHIM_PATH="${RES}/lib/liblertiva_cef_osr.dylib" \
  LERTIVAINT_CEF_SUBPROCESS_PATH="${RES}/bin/cef_subprocess_helper" \
  LERTIVAINT_PAINT_BACKEND=cef-embed \
  LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE=1 \
  LERTIVAINT_MACOS_SEATBELT_RENDERER=0 \
  LERTIVAINT_SANDBOX_ENFORCE=0 \
  LERTIVAINT_OSR_SHM=1 \
  DYLD_FRAMEWORK_PATH="${RES}/Frameworks" \
  DYLD_LIBRARY_PATH="${RES}/lib" \
  bash "${LAUNCH}"