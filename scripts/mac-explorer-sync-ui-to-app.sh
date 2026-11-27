#!/usr/bin/env bash
# Tauri .app içindeki gömülü kabuk UI (Contents/Resources/_up_/ui) — kaynak ağaçla eşitle.
# apply-local-build yalnızca MacOS ikilisini değiştirince WebKit eski index/main.js okuyabilir.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:?Lertivaint Explorer.app yolu gerekli}"
UI_SRC="${2:-${ROOT}/apps/explorer-desktop/ui}"
DEST="${APP}/Contents/Resources/_up_/ui"

if [[ ! -d "${UI_SRC}" ]]; then
  echo "[sync-ui] HATA: kaynak yok: ${UI_SRC}"
  exit 3
fi
if [[ ! -d "${APP}/Contents/MacOS" ]]; then
  echo "[sync-ui] HATA: geçersiz bundle: ${APP}"
  exit 3
fi

mkdir -p "${DEST}"
rsync -a \
  --delete \
  --exclude '.DS_Store' \
  "${UI_SRC}/" "${DEST}/"
echo "[sync-ui] ok: ${UI_SRC} → ${DEST}"