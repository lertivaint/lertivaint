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
  set +e
  MISSING="$(
    node -e "
      const fs = require('fs');
      const path = require('path');
      const dir = process.argv[1];
      const files = [
        'cpf3-fluidity-status-last.json',
        'cpf5-sandbox-status-last.json',
        'cpf6-web-compat-status-last.json',
        'cpf7-extensions-status-last.json',
        'cpf8-devtools-status-last.json',
        'cpf9-sync-status-last.json',
      ];
      const missing = files.filter((f) => !fs.existsSync(path.join(dir, f)));
      if (missing.length) {
        console.error('Eksik status:', missing.join(', '));
        console.error('Önce sıra 3–6:');
        console.error('  Explorer kapalı: osascript -e \\'quit app "Lertivaint Explorer"\\'');
        console.error('  bash scripts/mac-explorer-export-operator-parity-json.sh');
        console.error('  (açık Explorer: Hub yenile → shell_export_operator_parity_json_files veya Web Inspector invoke)');
        console.error('  bash scripts/mac-explorer-parity-faz-operator.sh prepare');
        process.exit(2);
      }
      console.log('OK: tüm CPF-3…9 status dosyaları mevcut');
    " "${RECORD_DIR}"
  )"
  AUDIT_RC=$?
  set -e
  echo "${MISSING}"
  if [[ "${AUDIT_RC}" -ne 0 ]]; then
    exit "${AUDIT_RC}"
  fi
else
  echo "skip: macOS status denetimi (not Darwin veya PARITY_REQUIRE_MAC_STATUS=0)"
fi

echo ""
echo "OK: holistic test — kapanış için: bash scripts/mac-explorer-parity-program-close.sh"