#!/usr/bin/env bash
# CPF-3R-10 — akıcılık program kapanış (repo; Mac: R-0 Hz + R-2 scroll notu).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-fluidity-program-complete-smoke ==="
echo "contract: cpf3-fluidity-program-complete-v1"

node "${ROOT}/scripts/verify-cpf3-fluidity-100-program-complete.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "operatör: Intel daily R-0 Hz + R-2 scroll + R-3 waiver tamam ise program kapısı yeşil"
fi

echo "OK: CPF-3 fluidity program-complete (CPF-3R-10)"