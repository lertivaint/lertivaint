#!/usr/bin/env bash
# Mac / agent — Explorer vitrin yayınından önce zorunlu kontroller.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[explorer-preflight] diagnose…"
if ! "${ROOT}/scripts/diagnose-mac-vitrin-tree.sh"; then
  echo "[explorer-preflight] HATA: diagnose başarısız (eksik sürüm veya shell-action dosyaları)"
  exit 1
fi

echo "[explorer-preflight] toolbar contract…"
node scripts/verify-explorer-toolbar-contract.mjs

if [[ "${SKIP_EXPLORER_PLAYWRIGHT:-}" != "1" ]] && command -v npx >/dev/null 2>&1; then
  echo "[explorer-preflight] Playwright smoke (SKIP_EXPLORER_PLAYWRIGHT=1 atla)"
  if bash "${ROOT}/scripts/ensure-playwright-deps.sh"; then
  npx playwright install chromium 2>/dev/null || true
  npx playwright test e2e/explorer-toolbar-smoke.spec.mjs --config playwright.config.mjs
  else
    echo "[explorer-preflight] UYARI: @playwright/test kurulamadı — yalnızca static contract"
  fi
fi

if [[ -f scripts/verify-vitrin-home-sync.mjs ]]; then
  echo "[explorer-preflight] vitrin home sync…"
  node scripts/verify-vitrin-home-sync.mjs
fi

echo "[explorer-preflight] ok — publish güvenli"