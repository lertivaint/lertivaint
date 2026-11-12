#!/usr/bin/env bash
# B12 — Android debug APK: static gate by default; full build when LERTIVAINT_ANDROID_BUILD=1.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

node scripts/gate-android-debug-apk.mjs

if [[ "${LERTIVAINT_ANDROID_BUILD:-0}" != "1" ]]; then
  echo "[android-apk] static gate only (export LERTIVAINT_ANDROID_BUILD=1 for cargo tauri android build)"
  exit 0
fi

APP_DIR="$ROOT/apps/explorer-desktop"
if ! cargo tauri android --version >/dev/null 2>&1; then
  echo "[android-apk] installing tauri-cli..."
  cargo install tauri-cli --version "^2.0" --locked
fi

cd "$APP_DIR"
echo "[android-apk] building debug APK (requires Android SDK + NDK)"
cargo tauri android build --apk --debug

echo "[android-apk] OK"
