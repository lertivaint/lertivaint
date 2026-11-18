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
UI_QUERY="$(grep 'SHELL_UI_MAIN_CACHE_QUERY:' apps/explorer-desktop/src-tauri/src/lib.rs 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1)"
BUNDLE_ID="com.lertivaint.explorer"
# Eski vitrin .app (0.0.24 öncesi el paketi)
LEGACY_BUNDLE_ID="xyz.lertivault.explorer.dev"

is_explorer_bundle() {
  [[ "$1" == "${BUNDLE_ID}" || "$1" == "${LEGACY_BUNDLE_ID}" ]]
}
echo "=== diagnose-mac-installed-explorer ==="
echo "kaynak Cargo: ${CARGO_VER}  wave: ${SRC_WAVE:-?}"

declare -a SEEN=()
already_seen() {
  local p="$1"
  local i n
  n="${#SEEN[@]}"
  [[ "${n}" -gt 0 ]] || return 1
  i=0
  while [[ "${i}" -lt "${n}" ]]; do
    if [[ "${SEEN[i]}" == "${p}" ]]; then
      return 0
    fi
    i=$((i + 1))
  done
  return 1
}
remember_app() {
  SEEN+=("$1")
}

scan_app() {
  local app="$1"
  [[ -d "${app}" ]] || return 0
  if already_seen "${app}"; then
    return 0
  fi
  remember_app "${app}"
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
  local bin="${app}/Contents/MacOS/explorer-desktop"
  if [[ -x "${bin}" ]]; then
    if strings "${bin}" 2>/dev/null | grep -q "main.js?v=${UI_QUERY:-MISSING}"; then
      echo "    gömülü UI: main.js?v=${UI_QUERY:-?} (ok)"
    else
      echo "    gömülü UI: main.js cache işareti YOK — eski build veya 0.0.26 öncesi"
      echo "      → bash scripts/mac-explorer-runtime-probe.sh"
    fi
    if strings "${bin}" 2>/dev/null | grep -q "${SRC_WAVE:-}"; then
      echo "    wave strings: ${SRC_WAVE:-?} (ok)"
    fi
  fi
  if [[ -n "${ui_index}" && -f "${ui_index}" ]]; then
    local cache_buster
    cache_buster="$(grep -o 'styles.css?v=[^"]*' "${ui_index}" 2>/dev/null | head -1 || true)"
    echo "    ui: ${ui_index}"
    echo "    css cache: ${cache_buster:-bilinmiyor}"
  fi
  if is_explorer_bundle "${bid}" && [[ "${ver}" != "${CARGO_VER}" ]]; then
    echo "    UYARI: kurulu ${ver} ≠ kaynak ${CARGO_VER} — DMG yeniden kur"
  fi
  if ! is_explorer_bundle "${bid}"; then
    echo "    NOT: farklı bundle id (Lertivaint Explorer değil)"
  fi
  if [[ "${bid}" == "${LEGACY_BUNDLE_ID}" ]]; then
    echo "    NOT: eski vitrin bundle id — git pull + yeniden publish (com.lertivaint.explorer)"
  fi
  if xattr -l "${app}" 2>/dev/null | grep -q 'com.apple.quarantine'; then
    echo "    Gatekeeper: quarantine AÇIK — uygulama açılmayabilir"
    echo "      Düzelt: xattr -dr com.apple.quarantine \"${app}\""
    echo "      veya: Sağ tık → Aç (ilk çalıştırma)"
  fi
}

LERTIVAINT_APP_COUNT=0

collect_apps_from_dir() {
  local dir="$1"
  local want_lertivaint_only="${2:-0}"
  [[ -d "${dir}" ]] || return 0
  while IFS= read -r app; do
    [[ -n "${app}" ]] || continue
    if [[ "${want_lertivaint_only}" == "1" ]] && [[ "${app}" != *Lertivaint* ]]; then
      continue
    fi
    local bid="?"
    if [[ -f "${app}/Contents/Info.plist" ]]; then
      bid="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "${app}/Contents/Info.plist" 2>/dev/null || echo '?')"
    fi
    if is_explorer_bundle "${bid}" || [[ "${app}" == *Lertivaint* ]]; then
      scan_app "${app}"
      if is_explorer_bundle "${bid}"; then
        LERTIVAINT_APP_COUNT=$((LERTIVAINT_APP_COUNT + 1))
      fi
    fi
  done < <(find "${dir}" -maxdepth 1 -type d -name '*.app' 2>/dev/null | sort)
}

# /Applications (isim wildcard yerine tüm .app — sonra bundle id ile süzülür)
for dir in "/Applications" "${HOME}/Applications"; do
  collect_apps_from_dir "${dir}" '*Lertivaint*.app'
  collect_apps_from_dir "${dir}" 'Lertivaint Explorer.app'
done

# Spotlight — bundle id (kurulum yolu farklı olsa da)
if command -v mdfind >/dev/null 2>&1; then
  while IFS= read -r app; do
    [[ -n "${app}" ]] || continue
  if [[ "${app}" == *.app ]]; then
    scan_app "${app}"
    LERTIVAINT_APP_COUNT=$((LERTIVAINT_APP_COUNT + 1))
  fi
  done < <(mdfind "kMDItemCFBundleIdentifier == '${BUNDLE_ID}' || kMDItemCFBundleIdentifier == '${LEGACY_BUNDLE_ID}'" 2>/dev/null | sort -u)
fi

# Yerel build / paketleme (DMG kurmadan `target/.../bundle` çalıştırılıyorsa)
LOCAL_SEARCH=(
  "${ROOT}/pack"
  "${ROOT}/dist/bundle/macos"
  "${ROOT}/apps/explorer-desktop/src-tauri/target/release/bundle/macos"
  "${ROOT}/apps/explorer-desktop/src-tauri/target/universal-apple-darwin/release/bundle/macos"
)
for dir in "${LOCAL_SEARCH[@]}"; do
  collect_apps_from_dir "${dir}" '*'
done

# Açık DMG (/Volumes)
for vol in /Volumes/*; do
  [[ -d "${vol}" ]] || continue
  collect_apps_from_dir "${vol}" '*Lertivaint*.app'
done

if pgrep -fl -i 'lertivaint|explorer-desktop' 2>/dev/null | grep -v 'diagnose-mac' | head -3 | grep -q .; then
  echo ""
  echo "çalışan süreç (örnek):"
  pgrep -fl -i 'lertivaint' 2>/dev/null | head -5 | sed 's/^/  /' || true
fi

PERSIST="${HOME}/Library/Application Support/lertivaint/profiles/default/shell-state.json"
if [[ -f "${PERSIST}" ]]; then
  echo ""
  echo "persist: var ($(wc -c <"${PERSIST}" | tr -d ' ') bayt) — ${PERSIST}"
else
  echo ""
  echo "persist: yok (henüz açılmadı veya reset sonrası)"
fi

echo ""
if [[ "${LERTIVAINT_APP_COUNT}" -eq 0 ]] && [[ "${#SEEN[@]}" -eq 0 ]]; then
  echo "HATA: Lertivaint Explorer .app bulunamadı (Applications, mdfind, dist, /Volumes)."
  echo "      DMG'yi aç → Lertivaint Explorer.app'i Applications'a sürükle → oradan çalıştır."
  echo "      DMG mount üzerinden çalıştırmak vitrin testinde yanıltıcı olabilir."
  exit 3
fi

echo "Beklenen şerit (uygulama içi): Premium · v${CARGO_VER} · ${SRC_WAVE:-?}"
echo "DMG: dist/Lertivaint_Explorer_${CARGO_VER}_unsigned_universal.dmg veya vitrin indirmesi"
echo ""
echo "Derin UI önbellek kontrolü: bash scripts/mac-explorer-runtime-probe.sh"