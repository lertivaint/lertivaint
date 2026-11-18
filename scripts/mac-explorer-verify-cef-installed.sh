#!/usr/bin/env bash
# Kurulu .app içinde R3 CEF gömülü mü? (omnibox HTTPS öncesi)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

APP="${1:-/Applications/Lertivaint Explorer.app}"
RES="${APP}/Contents/Resources/macos-beta-cef-resources"
MANIFEST="${RES}/cef-bundle-manifest.json"
FW="${RES}/Frameworks/Chromium Embedded Framework.framework"

echo "=== mac-explorer-verify-cef-installed ==="
echo "app: ${APP}"

if [[ ! -d "${APP}" ]]; then
  echo "HATA: .app yok — bash scripts/mac-explorer-apply-local-build.sh veya mac-explorer-apply-from-dmg.sh"
  exit 2
fi

if [[ ! -f "${MANIFEST}" ]]; then
  echo "CEF: YOK (vitrin/WebKit modu)"
  echo "  → bash scripts/mac-vitrin-publish-cef-auto.sh"
  echo "  → bash scripts/mac-explorer-apply-local-build.sh"
  exit 1
fi

grep -E '"staged"|"cef_framework_embedded"|"arch"' "${MANIFEST}" || true

if [[ ! -d "${FW}" ]]; then
  echo "HATA: manifest var ama Framework yok — eski/bozuk kurulum"
  exit 3
fi

BYTES="$(du -sk "${RES}" | awk '{print $1}')"
echo "OK: CEF stage ~$((BYTES / 1024)) MiB"
echo "Sıradaki: Explorer kapat/aç → omnibox https://example.com"
echo "  bash scripts/mac-explorer-cef-stage-status.sh  (repo dist/)"
echo "  bash scripts/mac-explorer-launch-trace.sh      (+ sekme IPC)"