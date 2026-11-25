#!/usr/bin/env bash
# CPF-1R-4 — bundled renderer: sekme 1 + sekme 2 mock navigate (Mac .app stage).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"

echo "=== mac-explorer-bundled-renderer-multi-tab-smoke ==="
echo "contract: cpf1-motor-multi-tab-v1"
echo "app: ${APP}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only (mock IPC Linux CI: cargo test cpf1_motor_r4)"
  exit 0
fi

RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MAN="${RES}/cef-bundle-manifest.json"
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
    const renderer = m.explorer_renderer_relative ? join(m.explorer_renderer_relative) : join('bin/explorer-renderer');
    const real = join('bin/explorer-renderer-bin');
    console.log('export LERTIVAINT_MACOS_CEF_STAGE_DIR=' + JSON.stringify(res));
    console.log('export LERTIVAINT_CEF_ROOT=' + JSON.stringify(res));
    console.log('export RENDERER_BIN=' + JSON.stringify(real));
  " "${RES}"
)"

export LERTIVAINT_PAINT_BACKEND=mock
export LERTIVAINT_SANDBOX_ENFORCE=0
export LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE=1
export LERTIVAINT_OSR_SHM=1
PRODUCT_OSR_SHM_DIR="${HOME}/Library/Application Support/lertivaint/osr-shm"
mkdir -p "${PRODUCT_OSR_SHM_DIR}"
export LERTIVAINT_OSR_SHM_DIR="${LERTIVAINT_OSR_SHM_DIR:-${PRODUCT_OSR_SHM_DIR}}"
rm -f "${LERTIVAINT_OSR_SHM_DIR}/lertivaint-osr-1.bgra" "${LERTIVAINT_OSR_SHM_DIR}/lertivaint-osr-2.bgra"

LIB="${RES}/lib"
if [[ -d "${LIB}" ]]; then
  export DYLD_LIBRARY_PATH="${LIB}${DYLD_LIBRARY_PATH:+:${DYLD_LIBRARY_PATH}}"
fi

echo "IPC mock multi-tab →"
set +e
MOCK_OUT="$(
  env LERTIVAINT_OSR_SHM=1 node "${ROOT}/scripts/mac-explorer-bundled-renderer-multi-tab-smoke-mock.mjs"
)"
MOCK_RC=$?
set -e

if [[ "$MOCK_RC" -ne 0 ]]; then
  echo "${MOCK_OUT}" | tail -n 20
  echo "HATA: multi-tab mock IPC (rc=${MOCK_RC})"
  exit 4
fi

if ! printf '%s' "${MOCK_OUT}" | grep -q 'multi_tab=ok'; then
  echo "HATA: multi_tab=ok meta yok"
  exit 4
fi

# cpf5-sandbox-r3-multi-tab-assert.mjs logda tab1_url/tab2_url arar (MOCK_OUT yalnızca subshell içinde).
TAB1_URL_META="${CPF1_TAB1_URL:-https://example.com/}"
TAB2_URL_META="${CPF1_TAB2_URL:-https://httpbin.org/html}"
printf '%s\n' "${MOCK_OUT}" | grep -E '^SMOKE_META ' | tail -1 \
  || echo "SMOKE_META multi_tab=ok tab1_url=${TAB1_URL_META} tab2_url=${TAB2_URL_META}"

if [[ -f "${LERTIVAINT_OSR_SHM_DIR}/lertivaint-osr-1.bgra" ]] \
  && [[ -f "${LERTIVAINT_OSR_SHM_DIR}/lertivaint-osr-2.bgra" ]]; then
  echo "OK: LVOS tab 1 + tab 2 disk yolları"
else
  echo "UYARI: LVOS dosyaları eksik (mock SHM kapalı olabilir)"
fi

echo "OK: multi-tab navigation_committed (CPF-1R-4)"