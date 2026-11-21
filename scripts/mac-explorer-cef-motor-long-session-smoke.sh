#!/usr/bin/env bash
# CPF-1R-7 — uzun oturum: golden 50×N tur + stamp (Mac .app).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
ROUNDS="${LERTIVAINT_CPF1_LONG_SESSION_ROUNDS:-4}"
PER_ROUND="${LERTIVAINT_CPF1_GOLDEN_NAV_LIMIT:-50}"
STAMP_DIR="${HOME}/Library/Application Support/lertivaint"
STAMP="${STAMP_DIR}/cef-motor-long-session.ok"

echo "=== mac-explorer-cef-motor-long-session-smoke ==="
echo "contract: cpf1-motor-long-session-v1"
echo "app: ${APP}"
echo "rounds: ${ROUNDS} × ${PER_ROUND} golden nav (hedef: 200 nav)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

TOTAL_NAV=0
FAIL=0
for r in $(seq 1 "${ROUNDS}"); do
  echo "--- long-session round ${r}/${ROUNDS} ---"
  set +e
  LERTIVAINT_CPF1_GOLDEN_NAV_LIMIT="${PER_ROUND}" \
    bash "${ROOT}/scripts/mac-explorer-cef-motor-memory-soak-smoke.sh" "${APP}"
  RC=$?
  set -e
  if [[ "${RC}" -ne 0 ]]; then
    echo "HATA: round ${r} rc=${RC}"
    FAIL=$((FAIL + 1))
    continue
  fi
  TOTAL_NAV=$((TOTAL_NAV + PER_ROUND))
done

if [[ "${FAIL}" -gt 0 ]]; then
  echo "HATA: ${FAIL} tur başarısız"
  exit 4
fi

mkdir -p "${STAMP_DIR}"
node -e "
  const fs = require('fs');
  const stamp = {
    contract: 'cpf1-motor-long-session-v1',
    nav_count: +process.argv[1],
    rounds: +process.argv[2],
    recorded_at: new Date().toISOString(),
    mode: 'mac-bundled',
    app: process.argv[3],
  };
  fs.writeFileSync(process.argv[4], JSON.stringify(stamp) + '\n');
" "${TOTAL_NAV}" "${ROUNDS}" "${APP}" "${STAMP}"

echo "OK: long session stamp → ${STAMP}"
echo "operatör: 4h tek oturum manuel not (R-7.3)"