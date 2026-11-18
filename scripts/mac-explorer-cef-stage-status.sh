#!/usr/bin/env bash
# P3 — Mac: CEF manifest + stage dizini (unsigned vitrin vs r3 pipeline).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

MANIFEST="${LERTIVAINT_MACOS_CEF_STAGE_DIR:-$ROOT/dist/macos-beta-cef-resources}/cef-bundle-manifest.json"
echo "[cef-stage] manifest: $MANIFEST"
if [[ ! -f "$MANIFEST" ]]; then
  echo "[cef-stage] manifest yok — vitrin iframe modu (beklenen)."
  echo "[cef-stage] Gerçek motor: ./scripts/mac-r3-cef-pipeline.sh"
  exit 0
fi
grep -E '"staged"|"cef_framework_embedded"|"arch"' "$MANIFEST" || true
if grep -q '"staged": true' "$MANIFEST"; then
  echo "[cef-stage] staged=true — paketlemeden önce Framework dosyalarını doğrulayın."
else
  echo "[cef-stage] staged=false — Explorer WebKit vitrin önizlemesi kullanır."
fi