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

if bash "${ROOT}/scripts/playwright-smoke-available.sh"; then
  echo "[explorer-preflight] Playwright smoke…"
  if bash "${ROOT}/scripts/ensure-playwright-deps.sh"; then
    if npx playwright install chromium; then
      npx playwright test e2e/explorer-toolbar-smoke.spec.mjs --config playwright.config.mjs
    else
      echo "[explorer-preflight] UYARI: chromium kurulamadı — yalnızca static contract (CI Linux doğrular)"
    fi
  else
    echo "[explorer-preflight] UYARI: @playwright/test kurulamadı — yalnızca static contract"
  fi
else
  echo "[explorer-preflight] Playwright smoke atlandı — verify-explorer-toolbar-contract yeterli"
fi

if [[ -f scripts/verify-vitrin-home-sync.mjs ]]; then
  echo "[explorer-preflight] vitrin home sync…"
  node scripts/verify-vitrin-home-sync.mjs
fi

echo "[explorer-preflight] ok — publish güvenli"