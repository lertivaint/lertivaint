#!/usr/bin/env bash
# Son canlı CEF navigate teşhis JSON (Explorer omnibox sonrası).
set -euo pipefail

DIAG="${HOME}/Library/Application Support/lertivaint/explorer-osr-last-nav.json"

echo "=== explorer-osr-last-nav ==="
if [[ ! -f "${DIAG}" ]]; then
  echo "yok: ${DIAG}"
  echo "Önce Explorer açıkken omnibox → https://example.com (veya Google)."
  echo "Beklenen dalga: 0.0.33-osr-input-diag (eski: osr-shm-launcher = boyama var, tıklama yok)"
  echo "Console.app / launch-trace: [explorer-osr-diag] pending | ok | err"
  exit 1
fi

if command -v python3 >/dev/null 2>&1; then
  python3 -m json.tool "${DIAG}"
  python3 - <<'PY' "${DIAG}"
import json, sys
path = sys.argv[1]
with open(path, encoding="utf-8") as f:
    d = json.load(f)
hint = d.get("operator_hint")
if hint:
    print("")
    print("=== operator_hint ===")
    print(hint)
PY
else
  cat "${DIAG}"
fi

SHM_DIR="${HOME}/Library/Application Support/lertivaint/osr-shm"
echo ""
echo "=== osr-shm dizini ==="
if [[ -d "${SHM_DIR}" ]]; then
  ls -la "${SHM_DIR}" 2>/dev/null | head -20
else
  echo "yok: ${SHM_DIR}"
fi