#!/usr/bin/env bash
set -euo pipefail
# Static site: deploy/lertivault-xyz → server document root (lertivault.xyz).
# Example: LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SRC="${ROOT}/deploy/lertivault-xyz"
DEST="${LERTIVAULT_DEST:-/var/www/lertivault-explorer}"
SSH_TARGET="${LERTIVAULT_SSH:?set LERTIVAULT_SSH e.g. root@37.230.105.99}"
PORT="${LERTIVAULT_PORT:-23422}"

rsync -avz --delete \
  --exclude '.git' \
  -e "ssh -p ${PORT}" \
  "${SRC}/" "${SSH_TARGET}:${DEST}/"

echo "deploy-lertivault-xyz: ok → ${SSH_TARGET}:${DEST}"