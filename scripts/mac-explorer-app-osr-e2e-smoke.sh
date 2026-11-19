#!/usr/bin/env bash
# .app kaynaklı tam OSR smoke paketi (CEF + runtime probe + parity matrix).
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
echo "=== mac-explorer-app-osr-e2e-smoke ==="
echo "smoke_contract: v41-osr-parity-p100-wave4 (main)"
echo "app: ${APP}"
echo "matrix: arch=${ARCH} macos=${OSV} profile=${LERTIVAINT_SMOKE_MATRIX_PROFILE:-auto}"

export LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE=1
export LERTIVAINT_SMOKE_ASSERT_FULL_SHM="${LERTIVAINT_SMOKE_ASSERT_FULL_SHM:-1}"
export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE="${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-1}"
export LERTIVAINT_SMOKE_ASSERT_PAINT_TICK="${LERTIVAINT_SMOKE_ASSERT_PAINT_TICK:-1}"
export LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION="${LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION:-1}"
export LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH="${LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH:-1}"
export LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN="${LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN:-1}"
export LERTIVAINT_SMOKE_REQUIRE_HELPERS="${LERTIVAINT_SMOKE_REQUIRE_HELPERS:-1}"

if [[ "${ARCH}" == "x86_64" ]]; then
  echo "intel_big_sur_profile: embedded CEF — OSR GPU/compositor sınırlı olabilir (cpu_fallback)"
  export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE="${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-0}"
fi

bash "${ROOT}/scripts/mac-explorer-runtime-probe.sh" || true
bash "${ROOT}/scripts/mac-explorer-shell-renderer-parity.sh" "${APP}" "${URL}"
if [[ "${LERTIVAINT_SKIP_GUI_SMOKE:-0}" != "1" ]]; then
  bash "${ROOT}/scripts/mac-explorer-app-gui-osr-smoke.sh" "${APP}"
fi