#!/usr/bin/env bash
# Intel Big Sur (x86_64) vs Apple Silicon (arm64) OSR parite matrisi.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
URL="${2:-https://example.com/}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

ARCH="$(uname -m)"
OSV="$(sw_vers -productVersion 2>/dev/null || echo unknown)"

echo "=== mac-explorer-osr-parity-matrix ==="
echo "smoke_contract: v42-osr-parity-p100-wave5 (main)"
echo "matrix: arch=${ARCH} macos=${OSV}"

case "${ARCH}" in
  arm64)
    export LERTIVAINT_SMOKE_MATRIX_PROFILE="apple_silicon_compositor"
    export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE="${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-1}"
    export LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE="${LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE:-1}"
    echo "profile: Apple Silicon — compositor + surface-visible zorunlu"
    ;;
  x86_64)
    export LERTIVAINT_SMOKE_MATRIX_PROFILE="intel_big_sur_embedded"
    export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE="${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-0}"
    export LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE="${LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE:-0}"
    echo "profile: Intel Big Sur — embedded CEF, CPU OSR (surface assert kapalı)"
    ;;
  *)
    export LERTIVAINT_SMOKE_MATRIX_PROFILE="macos_unknown_${ARCH}"
    export LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE=0
    echo "profile: unknown arch ${ARCH}"
    ;;
esac

exec bash "${ROOT}/scripts/mac-explorer-app-osr-e2e-smoke.sh" "${APP}" "${URL}"