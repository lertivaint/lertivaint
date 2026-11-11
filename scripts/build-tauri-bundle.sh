#!/usr/bin/env bash
# Build Tauri installable bundle (release tags). TAURI_BUNDLES defaults to appimage on Linux CI.
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="$ROOT/apps/explorer-desktop"
BUNDLES="${TAURI_BUNDLES:-appimage}"

if ! cargo tauri --version >/dev/null 2>&1; then
  echo "[tauri-bundle] installing tauri-cli..."
  cargo install tauri-cli --version "^2.0" --locked
fi

cd "$APP_DIR"
echo "[tauri-bundle] building bundles: $BUNDLES"
cargo tauri build --bundles "$BUNDLES"

BUNDLE_ROOT="$ROOT/target/release/bundle"
if [[ ! -d "$BUNDLE_ROOT" ]]; then
  BUNDLE_ROOT="$APP_DIR/src-tauri/target/release/bundle"
fi

mkdir -p "$ROOT/dist/bundle"
if [[ -d "$BUNDLE_ROOT" ]]; then
  find "$BUNDLE_ROOT" -type f \( -name '*.AppImage' -o -name '*.deb' -o -name '*.dmg' -o -name '*.app' -o -name '*.msi' -o -name '*.exe' \) -print0 |
    while IFS= read -r -d '' f; do
      cp "$f" "$ROOT/dist/bundle/"
      echo "[tauri-bundle] staged $(basename "$f")"
    done
else
  echo "[tauri-bundle] warning: no bundle output at $BUNDLE_ROOT"
fi
