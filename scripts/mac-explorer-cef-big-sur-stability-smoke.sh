#!/usr/bin/env bash
# CPF-1R-5 — Big Sur günlük stabilite: ICU + Helper.app + bundled nav (Mac .app).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"

echo "=== mac-explorer-cef-big-sur-stability-smoke ==="
echo "contract: cpf1-motor-big-sur-stability-v1"
echo "app: ${APP}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

bash "${ROOT}/scripts/mac-explorer-preflight-big-sur-skip.sh"

RES="${APP}/Contents/Resources/macos-beta-cef-resources"
if [[ ! -f "${RES}/cef-bundle-manifest.json" ]]; then
  echo "HATA: CEF stage yok: ${RES}/cef-bundle-manifest.json"
  exit 1
fi

if ! bash "${ROOT}/scripts/mac-explorer-cef-icu-status.sh" "${RES}"; then
  exit 5
fi

for helper in \
  "Lertivaint Explorer Renderer Helper.app" \
  "Lertivaint Explorer Renderer Helper (GPU).app" \
  "Lertivaint Explorer Renderer.app"; do
  H="${RES}/Frameworks/${helper}/Contents/MacOS"
  if [[ ! -d "${H}" ]]; then
    echo "HATA: ${helper} eksik — stage-macos-cef-helper-app.sh"
    exit 6
  fi
done
echo "OK: Renderer + Helper.app stage"

if grep -q 'export DYLD_FRAMEWORK_PATH' "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" 2>/dev/null; then
  echo "HATA: bundled smoke DYLD_FRAMEWORK_PATH export ediyor (Big Sur cef_load_library kırılır)"
  exit 7
fi

unset DYLD_FRAMEWORK_PATH
export LERTIVAINT_SMOKE_REQUIRE_HELPERS="${LERTIVAINT_SMOKE_REQUIRE_HELPERS:-1}"

echo "--- bundled nav (ICU + helper doğrulaması) ---"
if ! bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "https://example.com/"; then
  echo "HATA: bundled renderer smoke"
  exit 8
fi

echo "OK: Big Sur stability bundle (CPF-1R-5 repo kapısı)"
echo "operatör: 3 ardışık gün ≥2h günlük sürücü — crash/siyah ekran = 0 (MAC_EXPLORER_OPERATIONS.md)"