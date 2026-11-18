#!/usr/bin/env bash
# R3 repo kapısı — Mac pipeline scriptleri + dmg gömme sözleşmesi (canlı CEF yalnızca Mac'te).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
echo "[explorer-r3-gate] static contract"
node scripts/verify-r3-cef-ready.mjs
echo "[explorer-r3-gate] ok"