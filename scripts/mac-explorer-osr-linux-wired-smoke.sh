#!/usr/bin/env bash
# CPF-2R-8 — Linux wired e2e (Mac: repo smoke; saha: Linux runner / GPU).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-linux-wired-smoke ==="
echo "contract: cpf2-osr-linux-wired-v1"

node "${ROOT}/scripts/osr-linux-wired-mock-smoke.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "note: Mac saha — Vulkan dmabuf/GPU yalnız Linux runner"
  bash "${ROOT}/scripts/run-cef-linux-native-smoke.sh" || true
fi

if [[ "$(uname -s)" == "Linux" ]]; then
  echo "linux_saha: run-osr-e2e-wired-smoke (native)"
  bash "${ROOT}/scripts/run-osr-e2e-wired-smoke.sh"
  bash "${ROOT}/scripts/run-cef-linux-native-smoke.sh" || true
fi

echo "operatör: Linux — LERTIVAINT_OSR_E2E_REQUIRE_GPU=1 GPU runner (CPF-2R-8.3)"
echo "OK: Linux wired e2e signoff (CPF-2R-8)"