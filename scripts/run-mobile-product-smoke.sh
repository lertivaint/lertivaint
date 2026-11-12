#!/usr/bin/env bash
# B12 — mobile product smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[mobile-product] lertiva-mobile B12 tests"
cargo test -p lertiva-mobile b12_ -q
cargo test -p lertiva-mobile -q

echo "[mobile-product] Android static APK gate"
bash scripts/build-android-debug-apk.sh

echo "[mobile-product] iOS pipeline gate"
bash scripts/build-ios-gate.sh

echo "[mobile-product] OK"
