#!/usr/bin/env bash
# icudtl.dat — bundled CEF ICU kök neden teşhisi
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STAGE="${1:-/Applications/Lertivaint Explorer.app/Contents/Resources/macos-beta-cef-resources}"

echo "=== mac-explorer-cef-icu-status ==="
echo "stage: ${STAGE}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

paths=(
  "${STAGE}/Frameworks/Chromium Embedded Framework.framework/Resources/icudtl.dat"
  "${STAGE}/Resources/icudtl.dat"
  "${STAGE}/Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/Resources/icudtl.dat"
  "${STAGE}/Frameworks/Lertivaint Explorer Renderer Helper (GPU).app/Contents/Resources/icudtl.dat"
  "${STAGE}/Frameworks/Lertivaint Explorer Renderer.app/Contents/Resources/icudtl.dat"
)

for app in \
  "Lertivaint Explorer Renderer.app" \
  "Lertivaint Explorer Renderer Helper.app" \
  "Lertivaint Explorer Renderer Helper (GPU).app"; do
  fw="${STAGE}/Frameworks/${app}/Contents/Frameworks/Chromium Embedded Framework.framework"
  if [[ -L "${fw}" || -d "${fw}" ]]; then
    echo "OK: ${fw}"
  else
    echo "MISS: ${fw} (CEF ICU bundle lookup)"
  fi
done

ok=0
for p in "${paths[@]}"; do
  if [[ -f "${p}" ]]; then
  echo "OK: ${p}"
    ok=1
  else
  echo "MISS: ${p}"
  fi
done

if [[ "${ok}" -eq 0 ]]; then
  echo "HATA: icudtl.dat yok — cef_initialize ICU hatası (navigation_committed düşmez)"
  echo "  yeniden: bash scripts/mac-r3-cef-pipeline.sh"
  exit 1
fi

if [[ -n "${LERTIVAINT_CEF_MAIN_BUNDLE_PATH:-}" ]]; then
  icu="${LERTIVAINT_CEF_MAIN_BUNDLE_PATH}/Contents/Resources/icudtl.dat"
  if [[ ! -f "${icu}" ]]; then
    echo "UYARI: LERTIVAINT_CEF_MAIN_BUNDLE_PATH=${LERTIVAINT_CEF_MAIN_BUNDLE_PATH}"
    echo "  Explorer.app içinde icudtl.dat yok — bundled renderer için unset edin"
  fi
fi

echo "OK: ICU dosyası stage'de mevcut"