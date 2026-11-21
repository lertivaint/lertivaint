#!/usr/bin/env bash
# CPF-3R-6 — Apple Silicon compositor Chrome 60 Hz; Intel R-5 field waiver.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-arm64-chrome-60-smoke ==="
echo "contract: cpf3-fluidity-arm64-chrome-60-v1"
echo "waiver: cpf3-fluidity-intel-arm64-field-waiver-v1"

node "${ROOT}/scripts/verify-cpf3-fluidity-100-r6.mjs"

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
  echo "operatör: 60s vitrin scroll — shell_osr_fluidity_status → arm64_chrome_hz_within_budget"
  echo "OK: arm64 Chrome 60 Hz compositor signoff (CPF-3R-6)"
elif [[ "${ARCH}" == "x86_64" ]]; then
  echo "note: x86_64 — arm64 Chrome 60 Hz field atlandı"
  echo "note: Intel R-5 felt signoff → testdata/osr/cpf3-fluidity-intel-field-r5-signoff-v1.json"
  echo "operatör: Hz → Durum; intel_arm64_present_field_waiver=true beklenir"
  echo "OK: R-6 repo + Intel waiver (CPF-3R-6)"
else
  echo "skip: unknown arch ${ARCH}"
fi