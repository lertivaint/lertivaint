#!/usr/bin/env bash
# Kurulu .app — kaynak ağacıyla aynı sürüm/wave mi? (publish/diagnose bunu ölçmez)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[diagnose-installed] yalnızca macOS"
  exit 1
fi

CARGO_VER="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
SRC_WAVE="$(grep 'EXPLORER_SHELL_FIX_WAVE:' apps/explorer-desktop/src-tauri/src/lib.rs 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1)"
echo "=== diagnose-mac-installed-explorer ==="
echo "kaynak Cargo: ${CARGO_VER}  wave: ${SRC_WAVE:-?}"

scan_app() {
  local app="$1"
  [[ -d "${app}" ]] || return 0
  local plist="${app}/Contents/Info.plist"
  if [[ ! -f "${plist}" ]]; then
    echo "--- ${app} (Info.plist yok)"
    return 0
  fi
  local bid ver build
  bid="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "${plist}" 2>/dev/null || echo '?')"
  ver="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${plist}" 2>/dev/null || echo '?')"
  build="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleVersion' "${plist}" 2>/dev/null || echo '?')"
  echo "--- ${app}"
  echo "    bundle: ${bid}  version: ${ver}  build: ${build}"
  local res="${app}/Contents/Resources"
  local ui_index="${res}/_up_/src-tauri/ui/index.html"
  if [[ ! -f "${ui_index}" ]]; then
    ui_index="$(find "${res}" -path '*/ui/index.html' -print 2>/dev/null | head -1)"
  fi
  if [[ -n "${ui_index}" && -f "${ui_index}" ]]; then
    local cache_buster
    cache_buster="$(grep -o 'styles.css?v=[^"]*' "${ui_index}" 2>/dev/null | head -1 || true)"
    echo "    ui: ${ui_index}"
    echo "    css cache: ${cache_buster:-bilinmiyor}"
  else
    echo "    ui/index.html: pakette bulunamadı"
  fi
  if [[ "${ver}" != "${CARGO_VER}" ]]; then
    echo "    UYARI: kurulu ${ver} ≠ kaynak ${CARGO_VER} — DMG yeniden kur"
  fi
}

for dir in "/Applications" "${HOME}/Applications"; do
  [[ -d "${dir}" ]] || continue
  while IFS= read -r app; do
    scan_app "${app}"
  done < <(find "${dir}" -maxdepth 1 \( -iname 'Lertivaint*.app' -o -iname '*Explorer*.app' \) 2>/dev/null | sort)
done

PERSIST="${HOME}/Library/Application Support/lertivaint/profiles/default/shell-state.json"
if [[ -f "${PERSIST}" ]]; then
  echo "persist: var ($(wc -c <"${PERSIST}" | tr -d ' ') bayt) — ${PERSIST}"
else
  echo "persist: yok (temiz ilk açılış)"
fi
echo ""
echo "Beklenen şerit (uygulama içi): Premium · v${CARGO_VER} · ${SRC_WAVE:-?}"
echo "DMG: dist/Lertivaint_Explorer_${CARGO_VER}_unsigned_universal.dmg veya vitrin indirmesi"