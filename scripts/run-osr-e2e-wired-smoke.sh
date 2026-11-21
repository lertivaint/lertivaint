#!/usr/bin/env bash
# B5 / CPF-2R-8 — e2e_wired unit smoke; optional GPU runner hard gate.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[osr-e2e-wired] contract=cpf2-osr-linux-wired-v1"
echo "[osr-e2e-wired] core wired + production gate tests"
cargo test -p lertiva-core cef_scm_wgpu_e2e_wired -q
cargo test -p lertiva-core osr_production -q

REQUIRE_GPU="${LERTIVAINT_OSR_E2E_REQUIRE_GPU:-0}"
if [[ "$REQUIRE_GPU" == "1" || "$REQUIRE_GPU" == "true" ]]; then
  if [[ -e /dev/dri/renderD128 ]] || [[ -n "${LERTIVAINT_OSR_GPU_RUNNER:-}" ]]; then
    echo "[osr-e2e-wired] GPU runner prerequisites present"
  else
    echo "[osr-e2e-wired] LERTIVAINT_OSR_E2E_REQUIRE_GPU set but no DRI device — fail"
    exit 1
  fi
else
  echo "[osr-e2e-wired] documented skip: default CI (no GPU); set LERTIVAINT_OSR_E2E_REQUIRE_GPU=1 on GPU runners"
fi

echo "[osr-e2e-wired] OK"
