#!/usr/bin/env bash
# Geriye uyumluluk: sıra 1–2 → mac-explorer-parity-faz-operator.sh run --through 2
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
echo "=== mac-explorer-parity-faz1-faz2-operator (alias) ==="
echo "contract: parity-faz1-faz2-operator-v1 → parity-faz-operator-sequence-v1"
exec bash "${ROOT}/scripts/mac-explorer-parity-faz-operator.sh" run --through 2 "${APP}"