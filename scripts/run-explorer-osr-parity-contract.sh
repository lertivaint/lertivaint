#!/usr/bin/env bash
# CI: OSR P100 smoke sözleşmesi (Linux — Mac matris deploy sonrası).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
node scripts/verify-explorer-osr-resolution-chain.mjs
node scripts/verify-explorer-osr-compositor-gate.mjs
node scripts/verify-osr-p100-parity-matrix.mjs
node scripts/verify-osr-p100-parity-signoff.mjs
echo "explorer-osr-parity-contract: ok"