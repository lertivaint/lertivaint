#!/usr/bin/env bash
# Hazır .dmg vitrine (Cloud Agent Linux'ta scp ile alındıktan sonra).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
DMG="${1:-}"
if [[ -z "${DMG}" || ! -f "${DMG}" ]]; then
  echo "Usage: LERTIVAULT_SSH=... ./scripts/publish-vitrin-macos-from-dmg.sh path/to.dmg"
  exit 1
fi
node scripts/stage-vitrin-macos-release.mjs "${DMG}"
if [[ -n "${LERTIVAULT_SSH:-}" ]]; then
  ./scripts/deploy-lertivault-xyz.sh
fi
echo "[publish-vitrin-macos-from-dmg] ok"