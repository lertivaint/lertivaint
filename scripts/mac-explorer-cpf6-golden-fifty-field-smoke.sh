#!/usr/bin/env bash
# CPF-6 program R4 — golden 50 katalog alt küme bundled renderer smoke + kayıt.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf6-web-compat-r4-golden-fifty-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf6-golden-fifty-field-last.json"
GOLDEN_JSON="${ROOT}/testdata/web-compat/cpf6-golden-live-urls.json"
SMOKE="${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh"
LIMIT="${CPF6_GOLDEN_FIFTY_FIELD_URL_LIMIT:-10}"

echo "=== mac-explorer-cpf6-golden-fifty-field-smoke ==="
echo "contract: ${CONTRACT}"
echo "app: ${APP}"
echo "url_limit: ${LIMIT}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf6-golden-fifty-field-probe.mjs")"
  node -e "
    const fs = require('fs');
    const probe = JSON.parse(process.argv[1]);
    const record = {
      contract: process.argv[2],
      app_path: process.argv[3],
      golden_live_target: probe.golden_live_target,
      golden_live_url_count: probe.golden_live_url_count,
      url_limit: probe.url_limit,
      manifest_gate: 'verify-cpf6r4-golden-fifty.mjs',
      skipped_mac_smoke: true,
      recorded_at_ms: Date.now(),
    };
    fs.mkdirSync(require('path').dirname(process.argv[4]), { recursive: true });
    fs.writeFileSync(process.argv[4], JSON.stringify(record, null, 2) + '\\n');
  " "${PROBE_JSON}" "${CONTRACT}" "${APP}" "${RECORD_FILE}"
  echo "record: ${RECORD_FILE} (probe-only)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

if [[ ! -x "${SMOKE}" ]]; then
  echo "HATA: missing ${SMOKE}"
  exit 2
fi

PROBE_JSON="$(node "${ROOT}/scripts/mac-explorer-cpf6-golden-fifty-field-probe.mjs")"
URL_LIMIT="$(node -e "console.log(JSON.parse(process.argv[1]).url_limit)" "${PROBE_JSON}")"
GOLDEN_COUNT="$(node -e "console.log(JSON.parse(process.argv[1]).golden_live_url_count)" "${PROBE_JSON}")"

URLS=()
while IFS= read -r _url; do
  [[ -n "${_url}" ]] && URLS+=("${_url}")
done < <(
  node -e "
    const fs = require('fs');
    const limit = Number(process.argv[1]);
    const u = JSON.parse(fs.readFileSync(process.argv[2], 'utf8')).urls;
    u.slice(0, limit).forEach((x) => console.log(x));
  " "${URL_LIMIT}" "${GOLDEN_JSON}"
)

if [[ "${#URLS[@]}" -eq 0 ]]; then
  echo "HATA: golden URL seçilemedi"
  exit 1
fi

fail=0
PASSED_CSV=""
FAILED_CSV=""
for url in "${URLS[@]}"; do
  echo "--- ${url}"
  if bash "${SMOKE}" "${APP}" "${url}"; then
    if [[ -n "${PASSED_CSV}" ]]; then PASSED_CSV="${PASSED_CSV}|"; fi
    PASSED_CSV="${PASSED_CSV}${url}"
  else
    if [[ -n "${FAILED_CSV}" ]]; then FAILED_CSV="${FAILED_CSV}|"; fi
    FAILED_CSV="${FAILED_CSV}${url}"
    fail=$((fail + 1))
  fi
done

mkdir -p "${RECORD_DIR}"
CONTRACT="${CONTRACT}" APP_PATH="${APP}" URL_LIMIT="${URL_LIMIT}" GOLDEN_COUNT="${GOLDEN_COUNT}" \
  PASSED_CSV="${PASSED_CSV}" FAILED_CSV="${FAILED_CSV}" \
  RECORD_FILE="${RECORD_FILE}" node -e "
  const fs = require('fs');
  const split = (s) => (s ? s.split('|').filter(Boolean) : []);
  const passed = split(process.env.PASSED_CSV || '');
  const failed = split(process.env.FAILED_CSV || '');
  const record = {
    contract: process.env.CONTRACT,
    app_path: process.env.APP_PATH,
    golden_live_url_count: Number(process.env.GOLDEN_COUNT),
    golden_live_target: 50,
    url_limit: Number(process.env.URL_LIMIT),
    urls_attempted: [...passed, ...failed],
    urls_passed: passed,
    urls_failed: failed,
    passed_count: passed.length,
    failed_count: failed.length,
    manifest_gate: 'verify-cpf6r4-golden-fifty.mjs',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.env.RECORD_FILE, JSON.stringify(record, null, 2) + '\\n');
"

echo "record: ${RECORD_FILE}"

if [[ "${fail}" -gt 0 ]]; then
  echo "HATA: ${fail} golden URL başarısız"
  exit 1
fi

echo "OK: CPF-6 R4 golden-fifty field smoke (${#URLS[@]}/${GOLDEN_COUNT} URL)"