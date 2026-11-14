#!/usr/bin/env bash
set -euo pipefail
# Static site: deploy/lertivault-xyz → server document root (lertivault.xyz).
# Example: LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "${ROOT}"
node scripts/render-vitrin-updater-dev.mjs 2>/dev/null || node scripts/render-vitrin-home.mjs
SRC="${ROOT}/deploy/lertivault-xyz"
DEST="${LERTIVAULT_DEST:-/var/www/lertivault-explorer}"
SSH_TARGET="${LERTIVAULT_SSH:?set LERTIVAULT_SSH e.g. root@37.230.105.99}"
PORT="${LERTIVAULT_PORT:-23422}"
IDENTITY="${LERTIVAULT_SSH_IDENTITY:-}"
SSH_OPTS=(-p "${PORT}")
if [[ -n "${IDENTITY}" ]]; then
  SSH_OPTS+=(-i "${IDENTITY}" -o IdentitiesOnly=yes)
fi

# Yerel repoda dmg/AppImage yokken --delete uzaktaki vitrin binary'lerini silmesin.
rsync -avz --delete \
  --exclude '.git' \
  -f 'P releases/*.dmg' \
  -f 'P releases/*.AppImage' \
  -f 'P releases/*.tar.gz' \
  -f 'P releases/updater-dev.json' \
  -e "ssh ${SSH_OPTS[*]}" \
  "${SRC}/" "${SSH_TARGET}:${DEST}/"

echo "deploy-lertivault-xyz: ok → ${SSH_TARGET}:${DEST}"