#!/usr/bin/env bash
# Dβ3 — macOS OSR R3 unit smoke (+ genel e2e_wired mock).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[osr-macos-beta] lertiva-core osr_macos + b5 matrix"
cargo test -p lertiva-core osr_macos:: -q
cargo test -p lertiva-core b5_ -q

bash scripts/run-osr-e2e-wired-smoke.sh

if [[ "$(uname -s)" == "Darwin" ]]; then
  echo "[osr-macos-beta] darwin gate profile (env optional)"
  cargo test -p lertiva-core macos_r3_ready_on_darwin -q
else
  echo "[osr-macos-beta] skip darwin-only gate test (documented)"
fi

echo "[osr-macos-beta] OK"
