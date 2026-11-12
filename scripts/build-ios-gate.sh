#!/usr/bin/env bash
# B12 — iOS pipeline: static doc gate by default; full build when LERTIVAINT_IOS_BUILD=1.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

node scripts/gate-ios-build.mjs

if [[ "${LERTIVAINT_IOS_BUILD:-0}" != "1" ]]; then
  echo "[ios-gate] documented pipeline OK (export LERTIVAINT_IOS_BUILD=1 on macOS for full build)"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[ios-gate] full iOS build requires macOS runner"
  exit 1
fi

APP_DIR="$ROOT/apps/explorer-desktop"
if ! cargo tauri ios --version >/dev/null 2>&1; then
  cargo install tauri-cli --version "^2.0" --locked
fi

cd "$APP_DIR"
echo "[ios-gate] building iOS (simulator/debug — signing may be required)"
cargo tauri ios build --debug

echo "[ios-gate] OK"
