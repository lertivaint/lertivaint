#!/usr/bin/env bash
# B3 — üretim renderer profili + fixture URL navigate (mock backend, CI-safe).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

export LERTIVAINT_PRODUCTION_RENDERER=1
export LERTIVAINT_PRODUCTION_RENDERER_PROFILE=osr-e2e
export LERTIVAINT_DEPLOY_ENV=staging

echo "[cef-production-smoke] bridge production profile"
cargo test -p lertiva-bridge production_profile_osr_e2e -q

echo "[cef-production-smoke] renderer fixture navigations"
# B3 URLs: mock backend (shim path may be set for later native steps; avoid dlopen init in unit test).
LERTIVAINT_PAINT_BACKEND=mock cargo test -p lertiva-renderer b3_production_smoke -q

echo "[cef-production-smoke] explorer-renderer binary"
cargo build -p explorer-renderer -q
test -x target/debug/explorer-renderer

echo "[cef-production-smoke] OK"
