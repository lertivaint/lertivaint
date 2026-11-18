#!/usr/bin/env bash
# Workspace kökünde @playwright/test kurulu mu? (npx playwright ≠ proje devDependency)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ -e node_modules/@playwright/test/package.json ]]; then
  exit 0
fi

if [[ ! -f package.json ]]; then
  echo "[ensure-playwright-deps] package.json yok"
  exit 1
fi

if ! grep -q '"@playwright/test"' package.json; then
  echo "[ensure-playwright-deps] package.json içinde @playwright/test tanımlı değil"
  exit 1
fi

echo "[ensure-playwright-deps] npm install (root devDependencies)…"
npm install --ignore-scripts --no-audit --no-fund
if [[ ! -e node_modules/@playwright/test/package.json ]]; then
  echo "[ensure-playwright-deps] HATA: @playwright/test hâlâ yok"
  exit 1
fi