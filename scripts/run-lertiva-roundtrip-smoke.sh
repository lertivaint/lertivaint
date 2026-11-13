#!/usr/bin/env bash
# B6 — Lertiva auth + Zip/Arc/Page round-trip + mock HTTP.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[lertiva-roundtrip] auth + shell + presign error tests"
cargo test -p lertiva-integration-http b6_ -q
cargo test -p lertiva-shell b6_ -q
cargo test -p lertiva-bridge b6_presign -q

echo "[lertiva-roundtrip] mock HTTP Zip/Arc/Page"
node scripts/smoke-integration-mock.mjs

echo "[lertiva-roundtrip] OK"
