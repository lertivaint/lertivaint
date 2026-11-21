#!/usr/bin/env bash
# CPF-2R-3 — DPR / viewport stres (1x, 2x, lvos-primary + bundled).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=/dev/null
source "${ROOT}/scripts/osr-p100-smoke-asserts.env.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-dpr-stress-smoke ==="
echo "contract: cpf2-osr-dpr-stress-v1"
echo "asserts: dpr=${LERTIVAINT_SMOKE_ASSERT_OSR_DPR} lvos=${LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN}"

node "${ROOT}/scripts/osr-dpr-stress-mock-smoke.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: bundled .app (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "skip: missing app ${APP}"
  exit 0
fi

export LERTIVAINT_SMOKE_ASSERT_OSR_DPR=1
export LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN=1
bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}"
echo "operatör: harici monitör / scaling değişimi — 3 senaryo manuel (CPF-2R-3.3)"
echo "OK: DPR stress bundled (CPF-2R-3)"