#!/usr/bin/env bash
# Dβ2 — macOS CEF yerel smoke: her zaman mock B3; CEF kuruluysa verify + shim build.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[cef-macos-native] B3 mock smoke (CI-safe)"
bash scripts/run-cef-production-smoke.sh

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[cef-macos-native] skip native steps (not macOS)"
  exit 0
fi

export LERTIVAINT_CEF_ROOT="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"

if ! LERTIVAINT_CEF_OPTIONAL=1 node scripts/verify-cef.mjs; then
  echo "[cef-macos-native] CEF not installed under ${LERTIVAINT_CEF_ROOT}"
  echo "[cef-macos-native] see docs/CEF_BUILD.md (macOS arm64)"
  exit 0
fi

echo "[cef-macos-native] CEF present — build OSR shim"
node scripts/build-cef-osr-shim.mjs

shim_dir="$(cd target/cef-shim/build && pwd)"
export LERTIVAINT_CEF_SHIM_PATH="${LERTIVAINT_CEF_SHIM_PATH:-$shim_dir/liblertiva_cef_osr.dylib}"
export LERTIVAINT_CEF_SUBPROCESS_PATH="${LERTIVAINT_CEF_SUBPROCESS_PATH:-$shim_dir/cef_subprocess_helper}"

if [[ ! -f "$LERTIVAINT_CEF_SHIM_PATH" ]]; then
  echo "[cef-macos-native] missing shim: $LERTIVAINT_CEF_SHIM_PATH"
  exit 1
fi
if [[ ! -x "$LERTIVAINT_CEF_SUBPROCESS_PATH" ]]; then
  echo "[cef-macos-native] missing helper: $LERTIVAINT_CEF_SUBPROCESS_PATH"
  exit 1
fi

echo "[cef-macos-native] build explorer-renderer (cef-embed)"
cargo build -p explorer-renderer --features cef-embed -q
test -x target/debug/explorer-renderer

echo "[cef-macos-native] OK (native toolchain + shim; live navigate = manual Dβ3)"
exit 0
