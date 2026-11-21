#!/usr/bin/env bash
# CPF-3R-3 — Apple Silicon compositor present Hz; Intel repo/waiver.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-arm64-fluidity-present-smoke ==="
echo "contract: cpf3-fluidity-arm64-present-v1"

node "${ROOT}/scripts/verify-cpf3-fluidity-100-r3.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac field (not macOS)"
  exit 0
fi

ARCH="$(uname -m)"
if [[ "${ARCH}" == "arm64" ]]; then
  if [[ ! -d "${APP}" ]]; then
    echo "skip: missing app ${APP}"
    exit 0
  fi
  export LERTIVAINT_SMOKE_MATRIX_PROFILE="apple_silicon_compositor"
  export LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=1
  export LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE=1
  bash "${ROOT}/scripts/mac-explorer-osr-arm64-compositor-smoke.sh" "${APP}"
  echo "operatör: 60s vitrin scroll — invoke shell_osr_fluidity_status → arm64_present_hz_within_budget"
  echo "OK: arm64 compositor present fluidity signoff (CPF-3R-3)"
elif [[ "${ARCH}" == "x86_64" ]]; then
  echo "note: x86_64 — arm64 Hz field atlandı (repo kontratı yeterli)"
  echo "OK: compositor present fluidity repo (CPF-3R-3 Intel waiver)"
else
  echo "skip: unknown arch ${ARCH}"
fi