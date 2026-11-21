#!/usr/bin/env bash
# CPF-2R-2 — son kare + loading ghost; P100 chain assert ile bundled smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=/dev/null
source "${ROOT}/scripts/osr-p100-smoke-asserts.env.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-resize-ghost-smoke ==="
echo "contract: cpf2-osr-resize-ghost-v1"
echo "asserts: chain=${LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH} blank=${LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME}"

node "${ROOT}/scripts/osr-resize-ghost-mock-smoke.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: bundled .app (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "skip: missing app ${APP}"
  exit 0
fi

export LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH=1
export LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME=1
bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}"
echo "OK: resize/ghost bundled (CPF-2R-2)"