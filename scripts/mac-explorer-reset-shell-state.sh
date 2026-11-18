#!/usr/bin/env bash
# Mac — bozuk sekme persist / tab-limit hataları için explorer shell state sıfırlama.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[reset-shell-state] HATA: yalnızca macOS"
  exit 1
fi

APP_IDS=(
  "com.lertivaint.explorer"
  "xyz.lertivault.explorer.dev"
)

removed=0
for id in "${APP_IDS[@]}"; do
  base="$HOME/Library/Application Support/${id}"
  for rel in "shell-state.json" "profiles/default/shell-state.json" "shell-state-v39.json"; do
    path="${base}/${rel}"
    if [[ -f "${path}" ]]; then
      echo "[reset-shell-state] siliniyor: ${path}"
      rm -f "${path}"
      removed=$((removed + 1))
    fi
  done
  if [[ -d "${base}" ]]; then
    find "${base}" -maxdepth 3 -name 'shell-state*.json' -print -delete 2>/dev/null || true
  fi
done

if [[ "${removed}" -eq 0 ]]; then
  echo "[reset-shell-state] silinecek shell-state dosyası bulunamadı (app hiç açılmadı veya persist kapalı)"
else
  echo "[reset-shell-state] ok — Explorer'ı kapatıp yeniden açın"
fi