#!/usr/bin/env bash
# Parity program kapanışı — holistic test sonrası tüm field signoff + Intel program.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
CONTRACT="parity-faz-program-close-v1"

if [[ "${PARITY_SKIP_HOLISTIC:-0}" != "1" ]]; then
  echo "=== ön koşul: holistic test ==="
  bash "${ROOT}/scripts/mac-explorer-parity-holistic-test.sh"
  echo ""
fi

echo "=== mac-explorer-parity-program-close ==="
echo "contract: ${CONTRACT}  app: ${APP}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "HATA: program-close yalnızca macOS saha signoff için" >&2
  exit 2
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}" >&2
  exit 2
fi

FIELD_SIGNOFFS=(
  "mac-explorer-cpf3-field-100-signoff.sh"
  "mac-explorer-cpf5-sandbox-field-100-signoff.sh"
  "mac-explorer-cpf6-web-compat-field-100-signoff.sh"
  "mac-explorer-cpf7-extensions-field-100-signoff.sh"
  "mac-explorer-cpf8-devtools-field-100-signoff.sh"
  "mac-explorer-cpf9-sync-field-100-signoff.sh"
)

for script in "${FIELD_SIGNOFFS[@]}"; do
  echo ""
  echo ">>> ${script}"
  bash "${ROOT}/scripts/${script}" "${APP}"
done

echo ""
echo ">>> Intel field smokes + program signoff (suite --mac)"
bash "${ROOT}/scripts/mac-explorer-intel-field-saha-suite.sh" --mac "${APP}"

echo ""
echo "OK: ${CONTRACT} — parity program kapanış zinciri tamam"