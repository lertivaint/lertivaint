#!/usr/bin/env bash
# Mac — bozuk sekme persist / tab-limit hataları için explorer shell state sıfırlama.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[reset-shell-state] HATA: yalnızca macOS"
  exit 1
fi

# B2 persist (lertiva-shell `persist_path_for_profile`): …/lertivaint/profiles/<id>/shell-state.json
LERTIVAINT_SUPPORT="$HOME/Library/Application Support/lertivaint"
# Eski / deneysel Tauri bundle-id alt yolları
APP_IDS=(
  "com.lertivaint.explorer"
  "xyz.lertivault.explorer.dev"
)

removed=0
RESET_CEF="${LERTIVAINT_RESET_CEF:-0}"

if [[ "${RESET_CEF}" == "1" ]] || [[ "${RESET_CEF}" == "true" ]]; then
  echo "[reset-shell-state] Explorer süreçleri sonlandırılıyor (⌘Q / pkill)…"
  osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
  sleep 1
  pkill -f "Lertivaint Explorer Renderer" 2>/dev/null || true
  pkill -f "Lertivaint Explorer Helper" 2>/dev/null || true
  for cef_dir in \
    "${LERTIVAINT_SUPPORT}/cef" \
    "${LERTIVAINT_SUPPORT}/cef-recover" \
    "${LERTIVAINT_SUPPORT}/cef-sites"; do
    if [[ -d "${cef_dir}" ]]; then
      echo "[reset-shell-state] CEF önbelleği siliniyor: ${cef_dir}"
      rm -rf "${cef_dir}"
      removed=$((removed + 1))
    fi
  done
fi
remove_if_file() {
  local path="$1"
  if [[ -f "${path}" ]]; then
    echo "[reset-shell-state] siliniyor: ${path}"
    rm -f "${path}"
    removed=$((removed + 1))
  fi
}

for rel in \
  "shell-state.json" \
  "profiles/default/shell-state.json" \
  "shell-state-v39.json"; do
  remove_if_file "${LERTIVAINT_SUPPORT}/${rel}"
done
if [[ -d "${LERTIVAINT_SUPPORT}" ]]; then
  while IFS= read -r path; do
    [[ -n "${path}" ]] || continue
    remove_if_file "${path}"
  done < <(find "${LERTIVAINT_SUPPORT}" -maxdepth 4 -name 'shell-state*.json' -print 2>/dev/null)
fi

for id in "${APP_IDS[@]}"; do
  base="$HOME/Library/Application Support/${id}"
  for rel in "shell-state.json" "profiles/default/shell-state.json" "shell-state-v39.json"; do
    remove_if_file "${base}/${rel}"
  done
  if [[ -d "${base}" ]]; then
    while IFS= read -r path; do
      [[ -n "${path}" ]] || continue
      remove_if_file "${path}"
    done < <(find "${base}" -maxdepth 3 -name 'shell-state*.json' -print 2>/dev/null)
  fi
done

if [[ "${removed}" -eq 0 ]]; then
  echo "[reset-shell-state] silinecek shell-state dosyası bulunamadı"
  echo "  Beklenen yol (0.0.24+): ${LERTIVAINT_SUPPORT}/profiles/default/shell-state.json"
  echo "  Uygulama hiç açılmadıysa dosya yoktur — önce DMG'den kurup Explorer'ı bir kez çalıştırın."
  echo "  Persist kapalıysa: LERTIVAINT_SHELL_PERSIST=off"
else
  echo "[reset-shell-state] ok — Explorer'ı kapatıp yeniden açın"
fi