#!/usr/bin/env bash
# Parity bütünleşik test — faz hazırlıklarından sonra, kapanıştan önce.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="parity-faz-holistic-test-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
REQUIRE_MAC_STATUS="${PARITY_REQUIRE_MAC_STATUS:-1}"

echo "=== mac-explorer-parity-holistic-test ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-parity-faz-operator-sequence.mjs"
node "${ROOT}/scripts/verify-cpf-consumer-surface-program.mjs"
bash "${ROOT}/scripts/mac-explorer-intel-field-saha-suite.sh" --fast

if [[ "$(uname -s)" == "Darwin" && "${REQUIRE_MAC_STATUS}" == "1" ]]; then
  echo ""
  echo ">>> macOS status dosyası denetimi (CPF-3…9)"
  node "${ROOT}/scripts/parity-faz-holistic-mac-status-audit.mjs" "${RECORD_DIR}"
else
  echo "skip: macOS status denetimi (not Darwin veya PARITY_REQUIRE_MAC_STATUS=0)"
fi

echo ""
echo "OK: holistic test — kapanış için: bash scripts/mac-explorer-parity-program-close.sh"