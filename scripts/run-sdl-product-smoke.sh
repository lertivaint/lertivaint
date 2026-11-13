#!/usr/bin/env bash
# B8 — SDL ürün smoke (E8 tests + workflow contract, no live audit).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[sdl-product] core SDL + B8 tests"
cargo test -p lertiva-core sdl:: -q

echo "[sdl-product] OK"
