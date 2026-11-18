#!/usr/bin/env bash
# Sunucu / agent / CI — Explorer kabuk değişikliği merge öncesi zorunlu kapı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[explorer-ui-gate] static contract"
node scripts/verify-explorer-toolbar-contract.mjs

if [[ "${SKIP_EXPLORER_PLAYWRIGHT:-}" == "1" ]]; then
  echo "[explorer-ui-gate] SKIP_EXPLORER_PLAYWRIGHT=1 — Playwright atlandı"
  exit 0
fi

bash "${ROOT}/scripts/ensure-playwright-deps.sh"

if [[ "${CI:-}" == "true" ]] || [[ "${CI:-}" == "1" ]]; then
  npx playwright install chromium --with-deps 2>/dev/null || npx playwright install chromium
else
  npx playwright install chromium 2>/dev/null || true
fi

echo "[explorer-ui-gate] Playwright toolbar smoke"
npx playwright test e2e/explorer-toolbar-smoke.spec.mjs --config playwright.config.mjs

echo "[explorer-ui-gate] ok"