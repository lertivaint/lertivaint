#!/usr/bin/env bash
# Vitrin statik dosyaları (metin/manifest) — .dmg üretmez. Mac publish ayrı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

node scripts/render-vitrin-home.mjs
node scripts/verify-vitrin-home-sync.mjs

if [[ -z "${LERTIVAULT_SSH:-}" ]]; then
  echo "[vitrin-static-deploy-now] LERTIVAULT_SSH yok — yalnızca yerel render."
  echo "  export LERTIVAULT_SSH=root@HOST LERTIVAULT_PORT=23422"
  echo "  ./scripts/vitrin-static-deploy-now.sh"
  exit 1
fi

./scripts/deploy-lertivault-xyz.sh
node scripts/verify-live-vitrin-releases.mjs --quick --require-repo-version