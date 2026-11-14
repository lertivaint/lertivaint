#!/usr/bin/env bash
# B1 — measured line coverage smoke (lertiva-policy pilot crate).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

CRATE="${B1_COVERAGE_CRATE:-lertiva-policy}"
MIN_LINES="${B1_MIN_LINE_COVER:-90}"

if ! command -v cargo-llvm-cov >/dev/null 2>&1; then
  echo "[coverage-smoke] installing cargo-llvm-cov"
  cargo install cargo-llvm-cov --locked
fi

echo "[coverage-smoke] ${CRATE} (min line cover ${MIN_LINES}%)"
cargo llvm-cov -p "${CRATE}" \
  --ignore-filename-regex '/lib\.rs$' \
  --fail-under-lines "${MIN_LINES}" \
  --summary-only
echo "[coverage-smoke] OK"
