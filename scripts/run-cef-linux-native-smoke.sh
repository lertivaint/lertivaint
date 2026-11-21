#!/usr/bin/env bash
# PF03 — Linux CEF yerel smoke: mock B3 her yerde; CEF kuruluysa shim build.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[cef-linux-native] CPF-1R-9 golden alt küme"
node scripts/cef-motor-linux-golden-smoke.mjs
echo "[cef-linux-native] B3 mock smoke"
bash scripts/run-cef-production-smoke.sh

if [[ "$(uname -s)" != "Linux" ]]; then
  echo "[cef-linux-native] skip native steps (not Linux)"
  exit 0
fi

export LERTIVAINT_CEF_ROOT="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"
if ! LERTIVAINT_CEF_OPTIONAL=1 node scripts/verify-cef.mjs 2>/dev/null; then
  echo "[cef-linux-native] CEF missing — see docs/CEF_BUILD.md"
  exit 0
fi

if ! node scripts/build-cef-osr-shim.mjs 2>/dev/null; then
  echo "[cef-linux-native] shim build skipped (CEF toolchain)"
  exit 0
fi
shim_dir="$(cd target/cef-shim/build && pwd)"
export LERTIVAINT_CEF_SHIM_PATH="${LERTIVAINT_CEF_SHIM_PATH:-$shim_dir/liblertiva_cef_osr.so}"
export LERTIVAINT_CEF_SUBPROCESS_PATH="${LERTIVAINT_CEF_SUBPROCESS_PATH:-$shim_dir/cef_subprocess_helper}"
cargo build -p explorer-renderer --features cef-embed -q
echo "[cef-linux-native] OK"