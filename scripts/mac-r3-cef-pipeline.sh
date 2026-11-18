#!/usr/bin/env bash
# R3 — Big Sur Intel / Apple Silicon: CEF indir → shim → renderer → stage → dmg.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

# shellcheck source=mac-r3-env.sh
source "${ROOT}/scripts/mac-r3-env.sh" 2>/dev/null || {
  echo "[mac-r3] cmake PATH — CMake.app yok veya PATH'te değil"
  bash "${ROOT}/scripts/mac-cmake-status.sh" || true
  exit 1
}

echo "[mac-r3] repo sözleşmesi"
node scripts/verify-r3-cef-ready.mjs

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-r3] macOS gerekli"
  exit 1
fi

bash "$ROOT/scripts/mac-r3-deps-check.sh"

if [[ -n "${LERTIVAINT_CEF_ROOT:-}" && "$LERTIVAINT_CEF_ROOT" == *".ssh"* ]]; then
  echo "[mac-r3] HATA: LERTIVAINT_CEF_ROOT SSH yolu gibi görünüyor — unset edin."
  exit 1
fi
if [[ -n "${LERTIVAINT_CEF_ROOT:-}" ]]; then
  case "${LERTIVAINT_CEF_ROOT}" in
    *".app/"*|*"macos-beta-cef-resources"*|*/Applications/*)
      echo "[mac-r3] UYARI: LERTIVAINT_CEF_ROOT kurulu stage/.app — yok sayılıyor (shell export kalıntısı)"
      unset LERTIVAINT_CEF_ROOT
      ;;
  esac
fi
export LERTIVAINT_CEF_ROOT="${LERTIVAINT_CEF_ROOT:-$ROOT/third_party/cef}"
export LERTIVAINT_CEF_PIN="${LERTIVAINT_CEF_PIN:-132.3.2+g4997b2f+chromium-132.0.6834.161}"

cef_headers_ready() {
  node scripts/verify-cef-capi-headers.mjs
}

if ! cef_headers_ready; then
  echo "[mac-r3] CEF headers yok (placeholder README değil, gerçek binary gerekir)"
  echo "[mac-r3] indiriliyor (birkaç yüz MB, sabır)…"
  bash scripts/download-cef-macos.sh
fi
if ! cef_headers_ready; then
  echo "[mac-r3] HATA: CEF C API headers yok (include/cef_capi.h veya include/capi/) — indirme veya PIN kontrol"
  exit 1
fi
if ! node scripts/verify-cef.mjs; then
  echo "[mac-r3] HATA: verify-cef başarısız"
  exit 1
fi

echo "[mac-r3] OSR shim"
node scripts/build-cef-osr-shim.mjs
SHIM_DIR="$(cd target/cef-shim/build && pwd)"
export LERTIVAINT_CEF_SHIM_PATH="${LERTIVAINT_CEF_SHIM_PATH:-$SHIM_DIR/liblertiva_cef_osr.dylib}"
export LERTIVAINT_CEF_SUBPROCESS_PATH="${LERTIVAINT_CEF_SUBPROCESS_PATH:-$SHIM_DIR/cef_subprocess_helper}"

echo "[mac-r3] explorer-renderer (release, cef-embed)"
cargo build --release -p explorer-renderer --features cef-embed
export LERTIVAINT_RENDERER_BIN="$ROOT/target/release/explorer-renderer"

echo "[mac-r3] native smoke (shim + renderer)"
bash scripts/run-cef-macos-native-smoke.sh

echo "[mac-r3] stage CEF → dist/macos-beta-cef-resources"
bash scripts/stage-macos-cef-for-bundle.sh
if ! grep -q '"staged": true' dist/macos-beta-cef-resources/cef-bundle-manifest.json; then
  echo "[mac-r3] HATA: stage başarısız (staged=false). Framework yolu kontrol edin."
  exit 1
fi

if [[ "${MAC_R3_BUILD_DMG:-1}" == "1" ]]; then
  echo "[mac-r3] imzasız dmg (CEF gömülü)"
  bash scripts/package-macos-unsigned-dmg.sh
  if command -v node >/dev/null 2>&1; then
    DMG=$(ls -1 dist/Lertivaint_Explorer_*_unsigned_*.dmg 2>/dev/null | head -1 || true)
    if [[ -n "${DMG}" ]]; then
      node scripts/stage-vitrin-macos-release.mjs "${DMG}"
    else
      node scripts/render-vitrin-home.mjs
    fi
  fi
fi

if [[ "${MAC_R3_SKIP_LOCAL_INSTALL:-}" != "1" ]] &&
  [[ -x "${ROOT}/scripts/mac-explorer-apply-local-build.sh" ]]; then
  echo "[mac-r3] yerel kurulum (pack/ → Applications)"
  bash "${ROOT}/scripts/mac-explorer-apply-local-build.sh" || true
  if [[ -x "${ROOT}/scripts/mac-explorer-verify-cef-installed.sh" ]]; then
    bash "${ROOT}/scripts/mac-explorer-verify-cef-installed.sh" || true
  fi
  if [[ -x "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" ]]; then
    echo "[mac-r3] bundled renderer live IPC (CEF)"
    bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "/Applications/Lertivaint Explorer.app" || {
      echo "[mac-r3] HATA: bundled-renderer-smoke başarısız — Explorer OSR açmayacak"
      exit 1
    }
  fi
fi

if [[ -n "${LERTIVAULT_SSH:-}" ]]; then
  echo "[mac-r3] vitrin deploy"
  node scripts/stage-vitrin-macos-release.mjs dist/*.dmg
  ./scripts/deploy-lertivault-xyz.sh
fi

echo "[mac-r3] bitti."
echo "  Doğrula: omnibox → https://example.com veya start’tan MDN"
echo "  node scripts/verify-live-vitrin-releases.mjs --quick"