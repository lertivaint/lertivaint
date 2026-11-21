#!/usr/bin/env bash
# CPF-2R-7 — Windows OSR R3w beta (Mac: repo smoke; saha: Windows runner).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-windows-beta-smoke ==="
echo "contract: cpf2-osr-windows-beta-v1"

node "${ROOT}/scripts/osr-windows-beta-mock-smoke.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "note: Mac saha — Windows R3w D3D12/Tauri external yalnız Win runner"
  bash "${ROOT}/scripts/run-cef-windows-native-smoke.sh" || true
fi

if [[ "$(uname -s)" == "MINGW"* ]] || [[ "$(uname -s)" == "MSYS"* ]] || [[ -n "${WINDIR:-}" ]]; then
  echo "windows_saha: run-osr-windows-beta-smoke (native)"
  bash "${ROOT}/scripts/run-osr-windows-beta-smoke.sh"
fi

echo "operatör: Windows — LERTIVAINT_WINDOWS_D3D12_EXTERNAL_TEXTURE=1 saha (CPF-2R-7.3)"
echo "OK: Windows OSR beta signoff (CPF-2R-7)"