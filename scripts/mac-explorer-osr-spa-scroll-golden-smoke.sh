#!/usr/bin/env bash
# CPF-3R-5 — SPA scroll golden (Intel saha).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
SPA_URL="https://developer.mozilla.org/"

echo "=== mac-explorer-osr-spa-scroll-golden-smoke ==="
echo "contract: cpf3-fluidity-spa-scroll-golden-v1"
echo "url: ${SPA_URL}"

node "${ROOT}/scripts/verify-cpf3-fluidity-100-r5.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "operatör:"
  echo "  1) Explorer → ${SPA_URL}"
  echo "  2) 60s scroll (CPF-3R-2 jank penceresi)"
  echo "  3) Web Inspector Console (zsh DEĞİL):"
  echo "     await __TAURI__.core.invoke('shell_osr_fluidity_status').then(st => console.log(st.intel_felt_tier, st.hz_estimate, st.scroll_jank_within_budget))"
  echo "  Hedef: intel_felt_tier mid|aspirational; scroll_jank_within_budget true"
fi

echo "OK: CPF-3R-5 spa scroll golden"