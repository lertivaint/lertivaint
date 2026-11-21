#!/usr/bin/env bash
# CPF-2R-4 — Intel Big Sur: LVOS = görünen piksel (matris + bundled).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=/dev/null
source "${ROOT}/scripts/osr-p100-smoke-asserts.env.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-intel-lvos-signoff-smoke ==="
echo "contract: cpf2-osr-intel-lvos-v1"

node "${ROOT}/scripts/osr-intel-lvos-signoff-mock-smoke.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac matris (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "skip: missing app ${APP}"
  exit 0
fi

ARCH="$(uname -m)"
if [[ "${ARCH}" == "x86_64" ]]; then
  export LERTIVAINT_SMOKE_MATRIX_PROFILE="intel_big_sur_embedded"
  export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=0
  export LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE=0
  export LERTIVAINT_INTEL_GUI_SMOKE_CHAIN_ONLY=1
  bash "${ROOT}/scripts/mac-explorer-osr-parity-matrix.sh" "${APP}"
  echo "operatör: 3 screenshot — chain HUD chain-1:1, LVOS yolu, görünen piksel (CPF-2R-4.3)"
  echo "OK: Intel LVOS signoff (CPF-2R-4)"
elif [[ "${ARCH}" == "arm64" ]]; then
  echo "note: arm64 — Intel rubric mock OK; parity matrisi arm64 profil (R-5 compositor)"
  export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=1
  bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}"
  echo "OK: arm64 bundled baseline (CPF-2R-4 waiver)"
else
  echo "skip: unknown arch ${ARCH}"
fi