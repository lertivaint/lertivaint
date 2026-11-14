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

if [[ -f scripts/verify-vitrin-home-sync.mjs ]]; then
  echo "[explorer-preflight] vitrin home sync…"
  node scripts/verify-vitrin-home-sync.mjs
fi

echo "[explorer-preflight] ok — publish güvenli"