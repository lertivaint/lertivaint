#!/usr/bin/env bash
# Sign the first .app under dist/bundle (after tauri build).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="$ROOT/dist/bundle"

if [[ ! -d "$APP_DIR" ]]; then
  echo "[sign-mac-app] no dist/bundle — skip"
  exit 0
fi

APP="$(find "$APP_DIR" -maxdepth 2 -type d -name '*.app' | head -n1 || true)"
if [[ -z "$APP" ]]; then
  echo "[sign-mac-app] no .app in dist/bundle — skip"
  exit 0
fi

exec "$ROOT/scripts/sign-macos-artifact.sh" "$APP"
