#!/usr/bin/env bash
# origin/main → yerel main (yorum satırı yok — tek blokta yapıştırılabilir).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
git checkout main
git pull --ff-only origin main
TRUST_LINE="$(grep -n 'deferred_navigation_trusted(&nav' apps/explorer-desktop/src-tauri/src/lib.rs | head -1 || true)"
if [[ "${TRUST_LINE}" == *'&mut host'* ]]; then
  echo "[pull-main] deferred nav trust compile fix: ok"
else
  echo "[pull-main] UYARI: deferred_navigation_trusted hâlâ &host — #1437 main'de mi?"
  echo "  ${TRUST_LINE:-satır bulunamadı}"
  exit 2
fi
WAVE="$(grep -m1 'SHELL_UI_MAIN_CACHE_QUERY:' apps/explorer-desktop/src-tauri/src/lib.rs | sed -n 's/.*"\([^"]*\)".*/\1/p')"
echo "[pull-main] shell wave: ${WAVE:-?}"
if [[ -f "${ROOT}/scripts/pin-shell-ui-cache-query.mjs" ]]; then
  node "${ROOT}/scripts/pin-shell-ui-cache-query.mjs"
fi
echo "[pull-main] sonraki: bash scripts/mac-explorer-apply-local-build.sh"