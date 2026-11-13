#!/usr/bin/env bash
# B7 — dağıtım ürün smoke (unsigned / fake secrets).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[distribution-product] core B7 tests"
cargo test -p lertiva-core b7_ -q

echo "[distribution-product] staging updater dry-run"
node scripts/dry-run-updater-staging.mjs

echo "[distribution-product] linux release checksum dry-run"
node scripts/dry-run-release-linux.mjs

echo "[distribution-product] OK"
