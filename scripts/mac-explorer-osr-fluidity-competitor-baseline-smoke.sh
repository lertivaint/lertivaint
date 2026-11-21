#!/usr/bin/env bash
# CPF-3R-4 — rakip akıcılık baseline (operatör rubriği).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
OUT="${HOME}/Library/Application Support/lertivaint/cpf3-fluidity-competitor-baseline.json"

echo "=== mac-explorer-osr-fluidity-competitor-baseline-smoke ==="
echo "contract: cpf3-fluidity-competitor-rubric-v1"

node "${ROOT}/scripts/verify-cpf3-fluidity-100-r4.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "operatör: Explorer açıkken Web Inspector Console:"
  echo "  snap = await __TAURI__.core.invoke('shell_osr_fluidity_baseline_snapshot')"
  echo "  copy(JSON.stringify(snap, null, 2)) → ${OUT}"
  echo "senaryolar (sırayla): light_static (example.com 10s) → spa_scroll (60s scroll) → resize_dpr (pencere)"
  echo "her senaryo sonrası yeni snapshot; final dosyada scenarios[] doldurulmuş olmalı"
fi

echo "OK: CPF-3R-4 competitor fluidity baseline"