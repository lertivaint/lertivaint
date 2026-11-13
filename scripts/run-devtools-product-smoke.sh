#!/usr/bin/env bash
# B11 — DevTools product smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[devtools-product] core devtools + B11 tests"
cargo test -p lertiva-core devtools:: -q

echo "[devtools-product] B11 verifier"
node scripts/verify-b11-devtools-smoke.mjs

echo "[devtools-product] OK"
