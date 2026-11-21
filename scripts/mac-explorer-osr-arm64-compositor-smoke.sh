#!/usr/bin/env bash
# CPF-2R-5 — Apple Silicon: compositor capable + surface-visible + GUI smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=/dev/null
source "${ROOT}/scripts/osr-p100-smoke-asserts.env.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-arm64-compositor-smoke ==="
echo "contract: cpf2-osr-arm64-compositor-v1"

node "${ROOT}/scripts/osr-arm64-compositor-mock-smoke.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac matris (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "skip: missing app ${APP}"
  exit 0
fi

ARCH="$(uname -m)"
if [[ "${ARCH}" == "arm64" ]]; then
  export LERTIVAINT_SMOKE_MATRIX_PROFILE="apple_silicon_compositor"
  export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=1
  export LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE=1
  export LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE=1
  bash "${ROOT}/scripts/mac-explorer-osr-parity-matrix.sh" "${APP}"
  echo "operatör: resize + compositor attach — surface görünür (CPF-2R-5.3)"
  echo "OK: arm64 compositor signoff (CPF-2R-5)"
elif [[ "${ARCH}" == "x86_64" ]]; then
  echo "note: x86_64 — arm64 compositor matrisi atlandı (R-4 Intel yolu)"
  bash "${ROOT}/scripts/mac-explorer-compositor-attach-report.sh" "${APP}" || true
  node "${ROOT}/scripts/verify-explorer-osr-compositor-gate.mjs"
  echo "OK: compositor gate repo (CPF-2R-5 Intel waiver)"
else
  echo "skip: unknown arch ${ARCH}"
fi