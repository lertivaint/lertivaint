#!/usr/bin/env bash
# Copy tauri bundle output into dist/bundle (files + .app dirs).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP_DIR="$ROOT/apps/explorer-desktop"
BUNDLE_ROOT="$ROOT/target/release/bundle"
if [[ ! -d "$BUNDLE_ROOT" ]]; then
  BUNDLE_ROOT="$APP_DIR/src-tauri/target/release/bundle"
fi

mkdir -p "$ROOT/dist/bundle"

if [[ ! -d "$BUNDLE_ROOT" ]]; then
  echo "[tauri-stage] no bundle dir at $BUNDLE_ROOT" >&2
  exit 1
fi

while IFS= read -r -d '' f; do
  base="$(basename "$f")"
  if [[ -d "$f" && "$base" == *.app ]]; then
    rm -rf "$ROOT/dist/bundle/$base"
    cp -a "$f" "$ROOT/dist/bundle/$base"
    echo "[tauri-stage] staged $base/"
  else
    cp "$f" "$ROOT/dist/bundle/$base"
    echo "[tauri-stage] staged $base"
  fi
done < <(
  find "$BUNDLE_ROOT" -type f \( \
    -name '*.AppImage' -o -name '*.deb' -o -name '*.dmg' -o -name '*.msi' \
    \) -print0
)

while IFS= read -r -d '' d; do
  base="$(basename "$d")"
  rm -rf "$ROOT/dist/bundle/$base"
  cp -a "$d" "$ROOT/dist/bundle/$base"
  echo "[tauri-stage] staged $base/"
done < <(find "$BUNDLE_ROOT" -type d -name '*.app' -print0)
