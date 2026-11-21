#!/usr/bin/env bash
# PF04 / CPF-2R-7 — Windows OSR R3w unit smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[osr-windows-beta] contract=cpf2-osr-windows-beta-v1"
cargo test -p lertiva-core osr_windows:: -q
bash scripts/run-osr-e2e-wired-smoke.sh
echo "[osr-windows-beta] OK"
