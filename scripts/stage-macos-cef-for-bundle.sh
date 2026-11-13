#!/usr/bin/env bash
# Dβ5 — stage CEF Framework + helper paths for Tauri .app packaging (opt-in).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

OUT="${LERTIVAINT_MACOS_CEF_STAGE_DIR:-$ROOT/dist/macos-beta-cef-resources}"
CEF_ROOT="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[macos-cef-stage] skip (not macOS) — output contract only: $OUT"
  mkdir -p "$OUT"
  printf '%s\n' "# CEF stage placeholder (run on macOS with third_party/cef)" >"$OUT/README.txt"
  exit 0
fi

if ! LERTIVAINT_CEF_OPTIONAL=1 node scripts/verify-cef.mjs 2>/dev/null; then
  echo "[macos-cef-stage] CEF missing under $CEF_ROOT (documented skip)"
  mkdir -p "$OUT"
  exit 0
fi

FW=""
for candidate in \
  "$CEF_ROOT/Release/Chromium Embedded Framework.framework" \
  "$CEF_ROOT/Chromium Embedded Framework.framework"; do
  if [[ -d "$candidate" ]]; then
    FW="$candidate"
    break
  fi
done

if [[ -z "$FW" ]]; then
  echo "[macos-cef-stage] framework not found under $CEF_ROOT"
  exit 1
fi

mkdir -p "$OUT/Frameworks"
rm -rf "$OUT/Frameworks/Chromium Embedded Framework.framework"
cp -R "$FW" "$OUT/Frameworks/"

if [[ -d "$CEF_ROOT/Resources" ]]; then
  mkdir -p "$OUT/Resources"
  cp -R "$CEF_ROOT/Resources/." "$OUT/Resources/"
fi

HELPER="${LERTIVAINT_CEF_SUBPROCESS_PATH:-$ROOT/target/cef-shim/build/cef_subprocess_helper}"
if [[ -x "$HELPER" ]]; then
  mkdir -p "$OUT/bin"
  cp "$HELPER" "$OUT/bin/cef_subprocess_helper"
fi

echo "[macos-cef-stage] staged → $OUT"
