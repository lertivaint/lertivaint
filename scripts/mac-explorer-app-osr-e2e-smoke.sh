#!/usr/bin/env bash
# .app kaynaklı tam OSR smoke paketi (CEF + runtime probe + parity matrix).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=/dev/null
source "${ROOT}/scripts/osr-p100-smoke-asserts.env.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"
URL="${2:-https://example.com/}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

ARCH="$(uname -m)"
OSV="$(sw_vers -productVersion 2>/dev/null || echo unknown)"
echo "=== mac-explorer-app-osr-e2e-smoke ==="
echo "smoke_contract: ${OSR_P100_SMOKE_CONTRACT} (main)"
echo "app: ${APP}"
echo "matrix: arch=${ARCH} macos=${OSV} profile=${LERTIVAINT_SMOKE_MATRIX_PROFILE:-auto}"

export LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE=1
export LERTIVAINT_SMOKE_REQUIRE_HELPERS="${LERTIVAINT_SMOKE_REQUIRE_HELPERS:-1}"
export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE="${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-1}"

if [[ "${ARCH}" == "x86_64" ]]; then
  echo "intel_big_sur_profile: embedded CEF — OSR GPU/compositor sınırlı; wave6-8 CPU kapıları açık"
  export LERTIVAINT_SMOKE_MATRIX_PROFILE="${LERTIVAINT_SMOKE_MATRIX_PROFILE:-intel_big_sur_embedded}"
  export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE="${LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE:-0}"
  export LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE="${LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE:-0}"
elif [[ "${ARCH}" == "arm64" ]]; then
  export LERTIVAINT_SMOKE_MATRIX_PROFILE="${LERTIVAINT_SMOKE_MATRIX_PROFILE:-apple_silicon_compositor}"
  export LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE="${LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE:-1}"
fi

bash "${ROOT}/scripts/mac-explorer-runtime-probe.sh" || true
bash "${ROOT}/scripts/mac-explorer-shell-renderer-parity.sh" "${APP}" "${URL}"
if [[ "${LERTIVAINT_SKIP_GUI_SMOKE:-0}" != "1" ]]; then
  if [[ "${ARCH}" == "x86_64" ]] && [[ "${LERTIVAINT_INTEL_GUI_SMOKE_CHAIN_ONLY:-1}" == "1" ]]; then
    echo "OK: Intel matrix — bundled shell-renderer smoke kapısı (GUI in-shell cef_initialize kısıtı)"
    echo "skip: mac-explorer-app-gui-osr-smoke (x86_64; arm64 GUI smoke zorunlu)"
  else
    bash "${ROOT}/scripts/mac-explorer-app-gui-osr-smoke.sh" "${APP}"
  fi
fi