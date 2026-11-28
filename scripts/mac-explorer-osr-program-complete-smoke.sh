#!/usr/bin/env bash
# CPF-2R-10 — OSR program kapanış (repo verify; Mac saha: Intel P100 matrisi opsiyonel).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-program-complete-smoke ==="
echo "contract: cpf2-osr-program-complete-v1"

node "${ROOT}/scripts/verify-cpf2-osr-100-program-complete.mjs"
node "${ROOT}/scripts/verify-mac-osr-tab-sync-signoff.mjs"
node "${ROOT}/scripts/verify-mac-osr-daily-driver-signoff-chain.mjs"
node "${ROOT}/scripts/verify-mac-osr-program-signoff.mjs"
node "${ROOT}/scripts/verify-mac-osr-ship-lock-integration.mjs"
node "${ROOT}/scripts/verify-mac-osr-tab-sync-program-complete.mjs"
for v in \
  verify-mac-osr-same-site-multi-tab.mjs \
  verify-mac-osr-ui-paint-guard.mjs \
  verify-mac-osr-committed-tab-telemetry.mjs \
  verify-mac-osr-multi-window-routing.mjs \
  verify-mac-osr-input-cef-lag.mjs \
  verify-mac-osr-deferred-plan-queue.mjs \
  verify-mac-osr-renderer-mutex-scope.mjs \
  verify-mac-explorer-gui-osr-e2e-ci.mjs \
  verify-mac-osr-nav-ipc-recovery.mjs \
  verify-mac-osr-daily-driver-holistic-wave.mjs; do
  node "${ROOT}/scripts/${v}"
done

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "operatör: Intel P100 matris (R-4) + platform roster (R-9) canlı notu"
fi

echo "OK: CPF-2 OSR program-complete (CPF-2R-10)"