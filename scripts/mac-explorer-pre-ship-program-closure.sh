#!/usr/bin/env bash
# Mac pre-ship program kapanışı — apply-local-build + OSR/shell repo zinciri (cpf0 öncesi).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="/Applications/Lertivaint Explorer.app"
SKIP_BUILD=0
MAC_FIELD=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --skip-build) SKIP_BUILD=1; shift ;;
    --mac-field) MAC_FIELD=1; shift ;;
    -h|--help)
      echo "Usage: $0 [--skip-build] [--mac-field] [/Applications/Lertivaint Explorer.app]"
      echo "  Zincir: verify → [apply-local-build] → osr-repo-program-closure"
      echo "  --mac-field: sonra intel-daily-ship-gate (Faz 9 operatör kapısı; birkaç dk)"
      echo "  Tam kapı: bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""
      exit 0
      ;;
    *)
      APP="$1"
      shift
      ;;
  esac
done

echo "=== mac-explorer-pre-ship-program-closure ==="
echo "contract: mac-explorer-pre-ship-program-closure-v1"

node "${ROOT}/scripts/verify-mac-explorer-pre-ship-program-closure.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: apply-local-build + .app probe (not macOS)"
  exit 0
fi

if [[ "${SKIP_BUILD}" != "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-apply-local-build.sh"
fi

bash "${ROOT}/scripts/mac-explorer-osr-repo-program-closure.sh" "${APP}"

if [[ "${MAC_FIELD}" -eq 1 ]]; then
  echo "=== pre-ship --mac-field: intel-daily-ship-gate (Faz 9) ==="
  bash "${ROOT}/scripts/mac-explorer-intel-daily-ship-gate.sh" "${APP}"
  echo "SONRAKI (stamp): bash scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh --check --stamp \"${APP}\""
else
  echo "İsteğe bağlı saha: $0 --mac-field \"${APP}\""
fi
echo "SONRAKI: bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""