#!/usr/bin/env bash
# CPF-5 program R2 — kurulu .app içinde CEF subprocess helper sahayı doğrula (spawn + kayıt).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf5-sandbox-r2-cef-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf5-cef-helper-smoke-last.json"

echo "=== mac-explorer-cpf5-cef-helper-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MAN="${RES}/cef-bundle-manifest.json"
if [[ ! -f "${MAN}" ]]; then
  echo "HATA: ${MAN} yok — CEF stage yok"
  exit 3
fi

eval "$(
  node -e "
    const fs = require('fs');
    const res = process.argv[1];
    const m = JSON.parse(fs.readFileSync(res + '/cef-bundle-manifest.json', 'utf8'));
    const join = (rel) => res + '/' + String(rel || '').replace(/^\\//, '');
    const helper = join(m.subprocess_helper_relative || 'bin/cef_subprocess_helper');
    const fallbacks = [
      'Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper',
      'Frameworks/Lertivaint Explorer Helper.app/Contents/MacOS/Lertivaint Explorer Helper',
      m.subprocess_helper_relative || 'bin/cef_subprocess_helper',
    ];
    const bundles = fallbacks
      .map((rel) => join(rel).replace(/\\/Contents\\/MacOS\\/[^/]+$/, ''))
      .filter((p, i, a) => p.endsWith('.app') && a.indexOf(p) === i);
    console.log('export LERTIVAINT_CEF_ROOT=' + JSON.stringify(res));
    console.log('export CPF5_HELPER_PATH=' + JSON.stringify(helper));
    console.log('export CPF5_HELPER_APP_BUNDLES=' + JSON.stringify(bundles.join('|')));
  " "${RES}"
)"

if [[ ! -x "${CPF5_HELPER_PATH}" ]]; then
  echo "HATA: helper yok veya çalıştırılamıyor: ${CPF5_HELPER_PATH}"
  exit 4
fi

HELPER_KIND="$(file -b "${CPF5_HELPER_PATH}" 2>/dev/null || true)"
case "${HELPER_KIND}" in
  *Mach-O*) ;;
  *)
    echo "HATA: helper Mach-O değil: ${HELPER_KIND}"
    exit 5
    ;;
esac

echo "helper: ${CPF5_HELPER_PATH}"
echo "helper_kind: ${HELPER_KIND}"

export HELPER_PATH="${CPF5_HELPER_PATH}"
export LERTIVAINT_CEF_SUBPROCESS_PATH="${CPF5_HELPER_PATH}"
export LERTIVAINT_SANDBOX_ENFORCE=0
export LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE=1

SPAWN_JSON="$(
  node "${ROOT}/scripts/mac-explorer-cpf5-cef-helper-spawn.mjs"
)"
echo "spawn: ${SPAWN_JSON}"

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const spawn = JSON.parse(process.argv[1]);
  const record = {
    ok: true,
    contract: process.argv[2],
    app_path: process.argv[3],
    cef_root: process.env.LERTIVAINT_CEF_ROOT,
    helper_path: process.env.CPF5_HELPER_PATH,
    helper_kind: process.argv[4],
    helper_app_bundles: (process.env.CPF5_HELPER_APP_BUNDLES || '').split('|').filter(Boolean),
    helper_spawn: spawn,
    recorded_at_ms: Date.now(),
  };
  if (spawn.timed_out) {
    console.error('HATA: helper spawn timeout');
    process.exit(6);
  }
  fs.writeFileSync(process.argv[5], JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', process.argv[5]);
" "${SPAWN_JSON}" "${CONTRACT}" "${APP}" "${HELPER_KIND}" "${RECORD_FILE}"

echo "OK: CPF-5 R2 CEF helper field smoke"