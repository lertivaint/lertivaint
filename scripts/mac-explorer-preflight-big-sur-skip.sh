#!/usr/bin/env bash
# CPF-1R-5 — Intel Big Sur: Playwright/GUI smoke waiver + bundled CEF etiketi.
set -euo pipefail

echo "=== mac-explorer-preflight-big-sur-skip ==="
echo "contract: cpf1-motor-big-sur-preflight-v1"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only (Linux CI — bundled renderer + verify-cpf1-cef-motor-100-r5.mjs)"
  exit 0
fi

ARCH="$(uname -m)"
VER="$(sw_vers -productVersion 2>/dev/null || echo "0")"
MAJOR="${VER%%.*}"
echo "arch: ${ARCH}"
echo "macos: ${VER}"

if [[ "${ARCH}" == "x86_64" && -n "${MAJOR}" && "${MAJOR}" -le 11 ]]; then
  export LERTIVAINT_CPF1_BIG_SUR_INTEL="${LERTIVAINT_CPF1_BIG_SUR_INTEL:-1}"
  export LERTIVAINT_INTEL_GUI_SMOKE_CHAIN_ONLY="${LERTIVAINT_INTEL_GUI_SMOKE_CHAIN_ONLY:-1}"
  echo "label: cpf1-motor-big-sur-intel (Playwright atlanır; bundled IPC zorunlu)"
  if ! bash "$(cd "$(dirname "$0")" && pwd)/playwright-smoke-available.sh" >/dev/null 2>&1; then
    echo "OK: Playwright smoke waiver (Big Sur Intel)"
    exit 0
  fi
fi

echo "OK: tam smoke profili (Playwright uygun OS)"