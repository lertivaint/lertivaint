#!/usr/bin/env bash
# Mac OSR repo program kapanışı — tam cpf0-ship-lock öncesi hızlı verify + .app iğne taraması.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-repo-program-closure ==="
echo "contract: mac-osr-repo-program-closure-v1"

node "${ROOT}/scripts/verify-mac-osr-repo-program-closure.mjs"
for v in \
  verify-mac-osr-tab-sync-program-complete.mjs \
  verify-mac-osr-three-layer-program-signoff.mjs \
  verify-mac-osr-holistic-program-complete.mjs \
  verify-mac-osr-strict-three-layer-gate.mjs \
  verify-cpf2-cpf3-tab-sync-bridge.mjs \
  verify-shell-chrome-program-repo.mjs; do
  node "${ROOT}/scripts/${v}"
done

if [[ "$(uname -s)" == "Darwin" ]]; then
  bash "${ROOT}/scripts/mac-explorer-runtime-probe.sh" "${APP}"
  bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${APP}"
fi

echo "OK: Mac OSR repo program closure (P17–P22 + köprü); tam kapı: cpf0-ship-lock-verify.sh"