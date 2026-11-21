#!/usr/bin/env bash
# CPF-3R-7 — fused Hz field: MDN scroll + Hz panel (Intel compositor-live).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-fluidity-fusion-smoke ==="
echo "contract: cpf3-fluidity-osr-compositor-fusion-v1"

node "${ROOT}/scripts/verify-cpf3-fluidity-100-r7.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac field"
  exit 0
fi

ARCH="$(uname -m)"
echo "arch: ${ARCH}"
if [[ -d "${APP}" ]]; then
  echo "app: ${APP}"
else
  echo "note: app not installed — repo verify only"
fi
echo "operatör: MDN 60s scroll → Hz → Durum"
echo "  fused_hz_estimate / live_frame_hz_estimate / paint_tick_hz_estimate"
echo "  intel_felt_tier (fused ≥12)"
echo "OK: CPF-3R-7 fusion repo signoff"