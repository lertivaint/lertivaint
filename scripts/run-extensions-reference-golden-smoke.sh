#!/usr/bin/env bash
# CPF-7R-3 — 5 referans manifest yeşil (disk + digest).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

echo "[extensions-golden] cpf7 reference manifests"
cargo test -p lertiva-extensions cpf7_reference_golden_manifests_on_disk -q

echo "[extensions-golden] OK"