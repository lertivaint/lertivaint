#!/usr/bin/env bash
# Mac pre-ship program kapanışı — apply-local-build + OSR/shell repo zinciri (cpf0 öncesi).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
SKIP_BUILD=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --skip-build) SKIP_BUILD=1; shift ;;
    -h|--help)
      echo "Usage: $0 [--skip-build] [/Applications/Lertivaint Explorer.app]"
      echo "  Zincir: verify → [apply-local-build] → osr-repo-program-closure"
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
echo "SONRAKI: bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""