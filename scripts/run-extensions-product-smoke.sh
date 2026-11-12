#!/usr/bin/env bash
# B10 — extensions MVP smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[extensions-product] MVP load + policy-list"
cargo test -p lertiva-extensions b10_ -q

echo "[extensions-product] OK"
