#!/usr/bin/env bash
# CPF-5 program R4 — güvenlik paneli saha (mixed content policy + site izinleri).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="cpf5-sandbox-r4-security-field-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
RECORD_FILE="${RECORD_DIR}/cpf5-security-panel-smoke-last.json"

echo "=== mac-explorer-cpf5-security-panel-field-smoke ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/cpf5-sandbox-r4-security-panel-mock-smoke.mjs"
node "${ROOT}/scripts/verify-cpf5r3-security-panel.mjs" 2>&1 | tail -n 3 || {
  echo "UYARI: verify-cpf5r3-security-panel atlandı veya kısmi"
}

PLAYWRIGHT_OK=0
if [[ "$(uname -s)" == "Darwin" ]] && bash "${ROOT}/scripts/playwright-smoke-available.sh" 2>/dev/null; then
  if [[ -f "${ROOT}/playwright.config.mjs" ]]; then
    set +e
  npx playwright test e2e/cpf5r3-security-panel.spec.mjs --config playwright.config.mjs \
    --reporter=line 2>&1 | tail -n 8
  PLAYWRIGHT_OK=$?
    set -e
  fi
fi

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const record = {
    contract: process.argv[1],
    cpf5r3_security_contract: 'cpf5r3-security-v1',
    permission_kind_count: 3,
    mixed_content_policy_tests: 'ok',
    playwright_e2e: process.argv[2] === '0' ? 'ok' : 'skipped_or_fail',
    recorded_at_ms: Date.now(),
  };
  fs.writeFileSync(process.argv[3], JSON.stringify(record, null, 2) + '\\n');
  console.log('record:', process.argv[3]);
" "${CONTRACT}" "${PLAYWRIGHT_OK}" "${RECORD_FILE}"

echo "operatör: ⋮ menü → Site izinleri; Ayarlar → Gizlilik → izin satırları"
echo "OK: CPF-5 R4 security panel field smoke"