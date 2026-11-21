#!/usr/bin/env bash
# CPF-2R-9 — macOS / Windows / Linux OSR roster (PF04).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-platform-roster-smoke ==="
echo "contract: cpf2-osr-platform-roster-v1"

node "${ROOT}/scripts/osr-platform-roster-mock-smoke.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "note: Mac saha — tam P100 matris Intel/arm64 ayrı dumanları (R-4…R-6)"
fi

echo "operatör: üç platform CI roster yeşil + saha notları (CPF-2R-9.3)"
echo "OK: OSR platform roster signoff (CPF-2R-9)"