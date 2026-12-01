#!/usr/bin/env bash
# CPF-0 kapanış — vitrin + bundled OSR smoke + golden URL (macOS).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

cd "${ROOT}"
node scripts/verify-cpf0-ship-lock.mjs
node scripts/verify-shell-cursor-operator-matrix.mjs
node scripts/verify-cpf-intel-field-program-chain.mjs
node scripts/verify-shell-intel-field-program-chain.mjs
node scripts/verify-cpf2-osr-100-r0.mjs
node scripts/verify-cpf2-osr-100-r1.mjs
node scripts/verify-cpf2-osr-100-r2.mjs
node scripts/verify-cpf2-osr-100-r3.mjs
node scripts/verify-cpf2-osr-100-r4.mjs
node scripts/verify-cpf2-osr-100-r5.mjs
node scripts/verify-cpf2-osr-100-r6.mjs
node scripts/verify-cpf2-osr-100-r7.mjs
node scripts/verify-cpf2-osr-100-r8.mjs
node scripts/verify-cpf2-osr-100-r9.mjs
node scripts/verify-cpf2-osr-100-program-complete.mjs
node scripts/verify-cpf3-fluidity-budget.mjs
node scripts/verify-cpf3-fluidity-100-r0.mjs
node scripts/verify-cpf3-fluidity-100-r1.mjs
node scripts/verify-cpf3-fluidity-100-r2.mjs
node scripts/verify-cpf3-fluidity-100-r3.mjs
node scripts/verify-cpf3-fluidity-100-program-complete.mjs
node scripts/verify-cpf2-cpf3-tab-sync-bridge.mjs
node scripts/verify-cpf4-shell-parity.mjs
node scripts/verify-cpf4r0-shell-mac-daily.mjs
node scripts/verify-cpf4r1-omnibox.mjs
node scripts/verify-cpf4r2-tabs.mjs
node scripts/verify-cpf4r3-session.mjs
node scripts/verify-cpf4r4-profiles.mjs
node scripts/verify-cpf4r5-ui.mjs
node scripts/verify-cpf4r6-windows.mjs
node scripts/verify-cpf4-bookmark-folder-dnd.mjs
node scripts/verify-cpf4-download-shelf.mjs
node scripts/verify-cpf4r7-program-signoff.mjs
node scripts/verify-cpf5-sandbox-security.mjs
node scripts/verify-cpf5r0-sandbox-platform.mjs
node scripts/verify-cpf5r1-macos-sandbox.mjs
node scripts/verify-cpf5r2-windows-sandbox.mjs
node scripts/verify-cpf5r3-security-panel.mjs
node scripts/verify-cpf5r4-sdl-release.mjs
node scripts/verify-cpf5r7-program-signoff.mjs
node scripts/verify-cpf6r0-web-compat-catalog.mjs
node scripts/verify-cpf6r1-golden-smoke.mjs
node scripts/verify-cpf6r2-breakage-report.mjs
node scripts/verify-cpf6r3-wpt-subset.mjs
node scripts/verify-cpf6r4-golden-fifty.mjs
node scripts/verify-cpf6r7-program-signoff.mjs
node scripts/verify-cpf6-web-compat.mjs
node scripts/verify-cpf7r0-reference-catalog.mjs
node scripts/verify-cpf7r1-runtime-host-smoke.mjs
node scripts/verify-cpf7r2-sideload-signature.mjs
node scripts/verify-cpf7r3-golden-green.mjs
node scripts/verify-cpf7r7-program-signoff.mjs
node scripts/verify-cpf7-extensions-mv3.mjs
node scripts/verify-cpf8r0-devtools-catalog.mjs
node scripts/verify-cpf8-devtools.mjs
node scripts/verify-cpf8r7-program-signoff.mjs
node scripts/verify-cpf9-sync-pwa.mjs
node scripts/verify-cpf9r7-program-signoff.mjs
node scripts/verify-cpf10-distribution.mjs
node scripts/verify-cpf10r7-program-signoff.mjs
node scripts/verify-cpf11-lertiva-integration.mjs
node scripts/verify-cpf11r7-program-signoff.mjs
node scripts/verify-cpf12-mobile.mjs
node scripts/verify-cpf12r7-program-signoff.mjs
node scripts/verify-cpfprogramr7-program-signoff.mjs
node scripts/verify-cpfc2program-program-signoff.mjs
node scripts/verify-cpfshellchromeprogram-program-signoff.mjs
node scripts/verify-cpfshellprogramkapanis-program-signoff.mjs
node scripts/verify-cpfshellchromeprogramcomplete-program-signoff.mjs
node scripts/verify-cpfshellrealcompetitorprogram-program-signoff.mjs
node scripts/verify-real-competitor-ux.mjs
node scripts/verify-c2-shell-competitor.mjs
node scripts/verify-cpfshellc2programkapanis-program-signoff.mjs
node scripts/verify-b2-shell-e2e.mjs
node scripts/verify-cpfshellb2programkapanis-program-signoff.mjs
node scripts/verify-mac-osr-tab-sync-signoff.mjs
node scripts/verify-mac-osr-daily-driver-signoff-chain.mjs
node scripts/verify-mac-osr-program-signoff.mjs
node scripts/verify-mac-osr-ship-lock-integration.mjs
node scripts/verify-mac-osr-tab-sync-program-complete.mjs
node scripts/verify-mac-osr-three-layer-program-signoff.mjs
node scripts/verify-mac-osr-field-program-record.mjs
node scripts/verify-mac-osr-intel-paste-program-bridge.mjs
node scripts/verify-mac-osr-program-signoff-chain.mjs
node scripts/verify-mac-osr-holistic-program-complete.mjs
node scripts/verify-mac-osr-strict-three-layer-gate.mjs
node scripts/verify-mac-osr-deferred-plan-queue.mjs
node scripts/verify-mac-osr-renderer-mutex-scope.mjs
node scripts/verify-mac-explorer-gui-osr-e2e-ci.mjs
node scripts/verify-mac-osr-nav-ipc-recovery.mjs
node scripts/verify-mac-osr-daily-driver-holistic-wave.mjs

if [[ "$(uname -s)" == "Darwin" && -d "${APP}" ]]; then
  bash scripts/mac-explorer-osr-parity-matrix.sh "${APP}"
  bash scripts/mac-explorer-shell-daily-driver-smoke.sh "${APP}"
else
  echo "[cpf0-ship-lock] macOS .app yok; yalnızca verify-cpf0-ship-lock.mjs çalıştırıldı"
fi