#!/usr/bin/env bash
# Bizim vitrin hattı — Mac'te build + manifest + lertivault.xyz deploy (GitHub Release gerekmez).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[publish-vitrin-macos] macOS gerekli — build bu makinede çalışmaz"
  echo "  Alternatif: .dmg hazırsa → node scripts/stage-vitrin-macos-release.mjs <dosya.dmg>"
  exit 1
fi

bash scripts/package-macos-unsigned-dmg.sh
DMG=$(ls -1 dist/*.dmg 2>/dev/null | head -1)
if [[ -z "${DMG}" ]]; then
  echo "[publish-vitrin-macos] dist/*.dmg bulunamadı"
  exit 1
fi

node scripts/stage-vitrin-macos-release.mjs "${DMG}"

if [[ -n "${LERTIVAULT_SSH:-}" ]]; then
  ./scripts/deploy-lertivault-xyz.sh
  echo "[publish-vitrin-macos] canlı kontrol (isteğe bağlı): node scripts/verify-live-vitrin-releases.mjs"
else
  echo "[publish-vitrin-macos] LERTIVAULT_SSH yok — deploy için:"
  echo "  LERTIVAULT_SSH=root@HOST LERTIVAULT_PORT=23422 LERTIVAULT_SSH_IDENTITY=~/.ssh/key ./scripts/deploy-lertivault-xyz.sh"
  echo "  veya repo commit + agent deploy"
fi

echo "[publish-vitrin-macos] ok → ${DMG}"