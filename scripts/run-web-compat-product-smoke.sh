#!/usr/bin/env bash
# B9 — web-compat ürün smoke.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[web-compat-product] fixture count + categories"
cargo test -p lertiva-core web_compat:: -q

echo "[web-compat-product] OK"
