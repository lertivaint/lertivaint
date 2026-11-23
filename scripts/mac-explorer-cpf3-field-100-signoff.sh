#!/usr/bin/env bash
# CPF-3 Intel / Mac saha %100 — operatör signoff (matrix + fluidity repo + isteğe bağlı smokes).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf3-fluidity-field-100-signoff-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STATUS_FILE="${RECORD_DIR}/cpf3-fluidity-status-last.json"
RECORD_FILE="${RECORD_DIR}/cpf3-fluidity-field-100-signoff-last.json"

echo "=== mac-explorer-cpf3-field-100-signoff ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf3-field-100-signoff.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-parity-matrix.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-osr-fluidity-hz-jank-smoke.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${APP}" || true
fi

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const fixture = JSON.parse(fs.readFileSync(process.argv[1], 'utf8'));
  const statusPath = process.argv[2];
  const recordPath = process.argv[3];
  const contract = process.argv[4];
  const appPath = process.argv[5];
  let status = {};
  if (fs.existsSync(statusPath)) {
    try { status = JSON.parse(fs.readFileSync(statusPath, 'utf8')); } catch {}
  }
  const record = {
    contract,
    signed_at: new Date().toISOString(),
    app_path: appPath,
    targets: {
      intel_hz_min_percent: fixture.intel_hz_min_percent,
      scroll_jank_min_percent: fixture.scroll_jank_min_percent,
      arm64_present_min_percent: fixture.arm64_present_min_percent,
      felt_fluidity_min_percent: fixture.felt_fluidity_min_percent,
    },
    status_excerpt: {
      intel_hz_percent: status.intel_hz_percent ?? null,
      scroll_jank_percent: status.scroll_jank_percent ?? null,
      arm64_present_percent: status.arm64_present_percent ?? null,
    },
    cursor_operator_matrix: fixture.cursor_operator_matrix_required,
  };
  fs.writeFileSync(recordPath, JSON.stringify(record, null, 2));
  console.log('wrote', recordPath);
" \
  "${ROOT}/testdata/osr/cpf3-fluidity-field-100-signoff-fixture.json" \
  "${STATUS_FILE}" \
  "${RECORD_FILE}" \
  "${CONTRACT}" \
  "${APP}"

echo "OK: ${CONTRACT}"