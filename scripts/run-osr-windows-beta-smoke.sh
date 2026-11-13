#!/usr/bin/env bash
# PF04 — Windows OSR R3w unit smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cargo test -p lertiva-core osr_windows:: -q
bash scripts/run-osr-e2e-wired-smoke.sh
echo "[osr-windows-beta] OK"
