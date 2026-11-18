#!/usr/bin/env bash
# Mac: main sync → R3 sözleşme → CEF indir/build/stage → imzasız dmg (+ isteğe bağlı vitrin deploy).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# El testinden kalan export (.app/Contents/.../macos-beta-cef-resources) pipeline'ı bozar.
unset LERTIVAINT_CEF_ROOT LERTIVAINT_CEF_SHIM_PATH LERTIVAINT_CEF_SUBPROCESS_PATH
unset LERTIVAINT_MACOS_CEF_STAGE_DIR DYLD_FRAMEWORK_PATH DYLD_LIBRARY_PATH

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-vitrin-publish-cef-auto] HATA: yalnızca macOS"
  exit 1
fi

BRANCH="$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo unknown)"
if [[ "${BRANCH}" != "main" ]]; then
  echo "[mac-vitrin-publish-cef-auto] 1/3 main sync atlanıyor (branch=${BRANCH})"
else
  echo "[mac-vitrin-publish-cef-auto] 1/3 main sync"
  bash "${ROOT}/scripts/mac-sync-main-for-vitrin.sh"
fi

echo "[mac-vitrin-publish-cef-auto] 2/3 R3 sözleşme"
node scripts/verify-r3-cef-ready.mjs

echo "[mac-vitrin-publish-cef-auto] 3/3 R3 pipeline (CEF + renderer + dmg)"
exec bash "${ROOT}/scripts/mac-r3-cef-pipeline.sh" "$@"