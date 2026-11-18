#!/usr/bin/env bash
# Dβ5 — stage CEF Framework + helper paths for Tauri .app packaging (opt-in).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

OUT="${LERTIVAINT_MACOS_CEF_STAGE_DIR:-$ROOT/dist/macos-beta-cef-resources}"
CEF_ROOT="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"

HOST_ARCH="$(uname -m)"
case "$HOST_ARCH" in
  arm64) MANIFEST_ARCH=arm64 ;;
  x86_64) MANIFEST_ARCH=x86_64 ;;
  *) MANIFEST_ARCH="$HOST_ARCH" ;;
esac

write_manifest() {
  local staged="$1"
  local shim_rel="${2:-}"
  local embedded="${3:-false}"
  local renderer_rel="${4:-}"
  local subprocess_rel="${5:-Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper}"
  local renderer_bundle_rel="${6:-}"
  LERTIVAINT_CEF_MANIFEST_OUT="$OUT" \
  LERTIVAINT_CEF_MANIFEST_ARCH="$MANIFEST_ARCH" \
  LERTIVAINT_CEF_MANIFEST_STAGED="$staged" \
  LERTIVAINT_CEF_MANIFEST_EMBEDDED="$embedded" \
  LERTIVAINT_CEF_SHIM_REL="$shim_rel" \
  LERTIVAINT_CEF_RENDERER_REL="$renderer_rel" \
  LERTIVAINT_CEF_SUBPROCESS_REL="$subprocess_rel" \
  LERTIVAINT_CEF_RENDERER_BUNDLE_REL="$renderer_bundle_rel" \
    node "${ROOT}/scripts/write-cef-bundle-manifest.mjs"
}

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[macos-cef-stage] skip (not macOS) — output contract only: $OUT"
  mkdir -p "$OUT/Frameworks" "$OUT/bin"
  printf '%s\n' "# CEF stage placeholder (run on macOS with third_party/cef)" >"$OUT/README.txt"
  write_manifest false "" false "" "bin/cef_subprocess_helper"
  exit 0
fi

if ! LERTIVAINT_CEF_OPTIONAL=1 node scripts/verify-cef.mjs 2>/dev/null; then
  echo "[macos-cef-stage] CEF missing under $CEF_ROOT (documented skip)"
  mkdir -p "$OUT/Frameworks" "$OUT/bin"
  write_manifest false "" false "" "bin/cef_subprocess_helper"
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
  echo "[macos-cef-stage] framework not found under $CEF_ROOT (placeholder — vitrin/imzasız build)"
  mkdir -p "$OUT/Frameworks" "$OUT/bin"
  write_manifest false "" false "" "bin/cef_subprocess_helper"
  exit 0
fi

mkdir -p "$OUT/Frameworks"
rm -rf "$OUT/Frameworks/Chromium Embedded Framework.framework"
cp -R "$FW" "$OUT/Frameworks/"

# Broken layout from old absolute symlinks (dist/ → Applications breaks cef_load_library).
BAD_NESTED="${OUT}/Frameworks/Chromium Embedded Framework.framework/Chromium Embedded Framework.framework"
if [[ -L "${BAD_NESTED}" || -e "${BAD_NESTED}" ]] && [[ ! -d "${BAD_NESTED}/Versions" ]]; then
  rm -rf "${BAD_NESTED}"
  echo "[macos-cef-stage] removed bogus nested Chromium Embedded Framework.framework entry"
fi

sync_cef_resources() {
  local src="$1"
  if [[ ! -d "$src" ]] || [[ ! -f "$src/icudtl.dat" ]]; then
    return 1
  fi
  mkdir -p "$OUT/Resources"
  cp -R "$src/." "$OUT/Resources/"
  return 0
}

FW_RES="$OUT/Frameworks/Chromium Embedded Framework.framework/Resources"
if ! sync_cef_resources "$FW_RES"; then
  for candidate in \
    "$CEF_ROOT/Resources" \
    "$CEF_ROOT/Chromium Embedded Framework.framework/Resources" \
    "$CEF_ROOT/Release/Chromium Embedded Framework.framework/Resources"; do
    if sync_cef_resources "$candidate"; then
      break
    fi
  done
fi

if [[ ! -f "$OUT/Resources/icudtl.dat" && -f "$FW_RES/icudtl.dat" ]]; then
  mkdir -p "$OUT/Resources"
  cp -R "$FW_RES/." "$OUT/Resources/"
fi
if [[ ! -f "$OUT/Frameworks/Chromium Embedded Framework.framework/Resources/icudtl.dat" ]]; then
  echo "[macos-cef-stage] HATA: icudtl.dat yok — CEF stage bozuk"
  exit 1
fi

HELPER="${LERTIVAINT_CEF_SUBPROCESS_PATH:-$ROOT/target/cef-shim/build/cef_subprocess_helper}"
if [[ -x "$HELPER" ]]; then
  mkdir -p "$OUT/bin"
  cp "$HELPER" "$OUT/bin/cef_subprocess_helper"
  export LERTIVAINT_CEF_RENDERER_APP_NAME="${LERTIVAINT_CEF_RENDERER_APP_NAME:-Lertivaint Explorer Renderer}"
  bash "${ROOT}/scripts/stage-macos-cef-helper-app.sh" "$OUT"
  HELPER_APP="$OUT/Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper"
  if [[ -x "$HELPER_APP" ]]; then
    export LERTIVAINT_CEF_SUBPROCESS_PATH="$HELPER_APP"
  fi
fi

SHIM="${LERTIVAINT_CEF_SHIM_PATH:-$ROOT/target/cef-shim/build/liblertiva_cef_osr.dylib}"
SHIM_REL=""
if [[ -f "$SHIM" ]]; then
  mkdir -p "$OUT/lib"
  cp "$SHIM" "$OUT/lib/liblertiva_cef_osr.dylib"
  SHIM_REL="lib/liblertiva_cef_osr.dylib"
fi

RENDERER_BIN="${LERTIVAINT_RENDERER_BIN:-}"
if [[ -z "$RENDERER_BIN" ]]; then
  for candidate in "$ROOT/target/release/explorer-renderer" "$ROOT/target/debug/explorer-renderer"; do
    if [[ -x "$candidate" ]]; then
      RENDERER_BIN="$candidate"
      break
    fi
  done
fi
RENDERER_BIN="${RENDERER_BIN:-$ROOT/target/debug/explorer-renderer}"
RENDERER_REL=""
if [[ -x "$RENDERER_BIN" ]]; then
  mkdir -p "$OUT/bin"
  cp "$RENDERER_BIN" "$OUT/bin/explorer-renderer-bin"
  cp "${ROOT}/scripts/explorer-renderer-bundled-launch.sh" "$OUT/bin/explorer-renderer"
  chmod +x "$OUT/bin/explorer-renderer" "$OUT/bin/explorer-renderer-bin" 2>/dev/null || true
  bash "${ROOT}/scripts/stage-macos-cef-renderer-app.sh" "$OUT"
  RENDERER_REL="bin/explorer-renderer"
  echo "[macos-cef-stage] renderer launcher → bin/explorer-renderer (Renderer.app → explorer-renderer-bin)"
fi

SUBPROCESS_REL="bin/cef_subprocess_helper"
HELPER_APP="$OUT/Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper"
if [[ -x "$HELPER_APP" ]]; then
  SUBPROCESS_REL="Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper"
fi
RENDERER_BUNDLE_REL=""
RENDERER_APP_EXE="$OUT/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer"
if [[ -x "$RENDERER_APP_EXE" ]]; then
  RENDERER_BUNDLE_REL="Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer"
fi
write_manifest true "$SHIM_REL" true "$RENDERER_REL" "$SUBPROCESS_REL" "$RENDERER_BUNDLE_REL"
if [[ -f "${ROOT}/scripts/fix-macos-bundled-cef-rpath.sh" ]]; then
  bash "${ROOT}/scripts/fix-macos-bundled-cef-rpath.sh" "$OUT"
fi
# Tauri build.rs manifest okur; framework yalnızca package-macos-unsigned-dmg rsync ile .app'e gider.
chmod -R u+rwX "$OUT" 2>/dev/null || true
if command -v xattr >/dev/null 2>&1; then
  xattr -cr "$OUT" 2>/dev/null || true
fi
echo "[macos-cef-stage] staged → $OUT"
