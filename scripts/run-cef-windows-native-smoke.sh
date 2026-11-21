#!/usr/bin/env bash
# PF03 — Windows CEF yerel smoke: mock B3 her yerde; CEF kuruluysa shim build.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[cef-windows-native] CPF-1R-8 golden alt küme"
node scripts/cef-motor-windows-golden-smoke.mjs
echo "[cef-windows-native] B3 mock smoke"
bash scripts/run-cef-production-smoke.sh

case "$(uname -s)" in
  MINGW* | MSYS* | CYGWIN* | Windows_NT)
    ;;
  *)
    echo "[cef-windows-native] skip native steps (not Windows)"
    exit 0
    ;;
esac

export LERTIVAINT_CEF_ROOT="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"
if ! LERTIVAINT_CEF_OPTIONAL=1 node scripts/verify-cef.mjs 2>/dev/null; then
  echo "[cef-windows-native] CEF missing — see docs/CEF_BUILD.md"
  exit 0
fi

node scripts/build-cef-osr-shim.mjs
shim_dir="$(cd target/cef-shim/build && pwd)"
export LERTIVAINT_CEF_SHIM_PATH="${LERTIVAINT_CEF_SHIM_PATH:-$shim_dir/liblertiva_cef_osr.dll}"
export LERTIVAINT_CEF_SUBPROCESS_PATH="${LERTIVAINT_CEF_SUBPROCESS_PATH:-$shim_dir/cef_subprocess_helper.exe}"
cargo build -p explorer-renderer --features cef-embed -q
echo "[cef-windows-native] OK"
