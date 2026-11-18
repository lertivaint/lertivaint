#!/usr/bin/env bash
# Tek komut: main sync + doğrulama + unsigned macOS vitrin publish (yorum satırı gerekmez).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-vitrin-publish-auto] HATA: yalnızca macOS"
  exit 1
fi

if [[ "${MAC_VITRIN_SKIP_MAIN_SYNC:-}" == "1" ]]; then
  echo "[mac-vitrin-publish-auto] 1/3 main sync ATLANDI (MAC_VITRIN_SKIP_MAIN_SYNC=1)"
  echo "[mac-vitrin-publish-auto] HEAD (bu dal derlenir):"
  git log -1 --oneline
  if ! grep -q 'main\.js?v=' apps/explorer-desktop/ui/index.html 2>/dev/null; then
    echo "[mac-vitrin-publish-auto] UYARI: index.html içinde main.js?v= YOK — +/sekme fix main'de olmayabilir (#828 dalı)"
  fi
  if ! "${ROOT}/scripts/diagnose-mac-vitrin-tree.sh"; then
    echo "[mac-vitrin-publish-auto] HATA: diagnose — 0.0.18 + shell_fix_wave gerekli (PR #814 dalı)"
    exit 1
  fi
else
  echo "[mac-vitrin-publish-auto] 1/3 main sync"
  bash "${ROOT}/scripts/mac-sync-main-for-vitrin.sh"
fi

echo "[mac-vitrin-publish-auto] 2/3 preflight"
bash "${ROOT}/scripts/explorer-publish-preflight.sh"

echo "[mac-vitrin-publish-auto] 3/3 publish (kabuk + iframe NTP; gerçek web için CEF gerekir)"
echo "[mac-vitrin-publish-auto] Tek komut 0.0.27: bash scripts/mac-vitrin-ship-027-now.sh"
bash "${ROOT}/scripts/publish-vitrin-macos-unsigned.sh" "$@"