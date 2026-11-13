#!/usr/bin/env bash
# B13 — sync / PWA product smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[sync-pwa-product] lertiva-sync B13 tests"
cargo test -p lertiva-sync b13_ -q
cargo test -p lertiva-sync -q

echo "[sync-pwa-product] OK"
