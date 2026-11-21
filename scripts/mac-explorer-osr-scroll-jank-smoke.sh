#!/usr/bin/env bash
# CPF-3R-2 — scroll jank telemetry contract (repo + optional bundled).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

echo "=== mac-explorer-osr-scroll-jank-smoke ==="
echo "contract: cpf3-fluidity-scroll-jank-v1"

node "${ROOT}/scripts/osr-fluidity-scroll-jank-mock-smoke.mjs"
node "${ROOT}/scripts/verify-cpf3-fluidity-100-r2.mjs"

echo "operatör: 60s scroll on heavy page; invoke shell_osr_fluidity_status → scroll_jank_within_budget"
echo "OK: fluidity scroll jank signoff (CPF-3R-2)"