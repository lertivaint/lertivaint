#!/usr/bin/env bash
# Parity sırası: Faz 1 (CPF-3 fluidity field) → Faz 2 (CPF-5 sandbox field export + signoff).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-parity-faz1-faz2-operator ==="
echo "contract: parity-faz1-faz2-operator-v1"
echo ""
echo "Faz 1 (CPF-3) — ship: git pull origin main && bash scripts/mac-vitrin-publish-cef-auto.sh"
echo "  1) https://example.com/ — Hub kapalı — 30 sn scroll"
echo "  2) ⌥⌘F → Akıcılık"
echo "  3) Aşağıdaki CPF-3 signoff"
echo ""

bash "${ROOT}/scripts/mac-explorer-cpf3-field-100-signoff.sh" "${APP}"

echo ""
echo "Faz 2 (CPF-5) — Explorer açık:"
echo "  1) Geliştirici hub → Sandbox saha dışa aktar (cpf5-sandbox-status-last.json)"
echo "  2) İsteğe bağlı: 2 origin sekmesi (example.com + MDN) — site isolation"
echo "  3) Aşağıdaki CPF-5 signoff"
echo ""

bash "${ROOT}/scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh" "${APP}"

echo ""
echo "OK: Faz 1 + Faz 2 operatör zinciri tamam"
echo "Sonraki (Faz 3): CPF-8 — cpf8-devtools-status-last.json + production_gate (docs/CPF8_DEVTOOLS_100.md)"