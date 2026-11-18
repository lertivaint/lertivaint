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
echo "NOT: vitrin .app içinde ui/index.html yoksa normal — UI explorer-desktop ikilisine gömülü."
echo "      Köprü: bash scripts/mac-explorer-quick-strings.sh"
echo ""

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

APPS_IN_APPLICATIONS=0
APPLICATIONS_BAD=0
VOLUME_SCAN_COUNT=0
VOLUME_SCAN_MAX="${MAC_DIAGNOSE_VOLUME_MAX:-2}"

probe_embedded_ui_markers() {
  local bin="$1"
  local s
  s="$(strings "${bin}" 2>/dev/null || true)"
  if [[ -n "${UI_QUERY}" ]] && grep -Fq "main.js?v=${UI_QUERY}" <<<"${s}"; then
    echo "    gömülü UI: main.js?v=${UI_QUERY} (ok)"
  elif grep -Fq "const i18nReady = initI18n()" <<<"${s}"; then
    echo "    gömülü UI: i18nReady defer (0.0.26+ ok)"
    if [[ -n "${UI_QUERY}" ]] && ! grep -Fq "main.js?v=${UI_QUERY}" <<<"${s}"; then
      echo "    gömülü UI: main.js?v= yok — 0.0.27 publish / #828 gerekir (WebKit önbellek riski)"
    fi
  else
    echo "    gömülü UI: eski kabuk (i18nReady yok) — yeniden publish"
  fi
  if [[ -n "${SRC_WAVE}" ]] && grep -Fq "${SRC_WAVE}" <<<"${s}"; then
    echo "    wave strings: ${SRC_WAVE} (ok)"
  elif grep -Fq "0.0.26-shell-boot-order" <<<"${s}"; then
    echo "    wave strings: 0.0.26-shell-boot-order (ikili)"
  fi
}

scan_app() {
  local app="$1"
  local from_volumes="${2:-0}"
  local app="$1"
  [[ -d "${app}" ]] || return 0
  if already_seen "${app}"; then
    return 0
  fi
  remember_app "${app}"
  if [[ "${from_volumes}" == "1" ]]; then
  VOLUME_SCAN_COUNT=$((VOLUME_SCAN_COUNT + 1))
    if [[ "${VOLUME_SCAN_COUNT}" -gt "${VOLUME_SCAN_MAX}" ]]; then
      return 0
    fi
  fi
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
    probe_embedded_ui_markers "${bin}"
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
  local from_volumes="${3:-0}"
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
      scan_app "${app}" "${from_volumes}"
      if is_explorer_bundle "${bid}"; then
        LERTIVAINT_APP_COUNT=$((LERTIVAINT_APP_COUNT + 1))
        if [[ "${from_volumes}" != "1" ]] && [[ "${dir}" == "/Applications" || "${dir}" == "${HOME}/Applications" ]]; then
          APPS_IN_APPLICATIONS=$((APPS_IN_APPLICATIONS + 1))
        fi
      fi
    fi
  done < <(find "${dir}" -maxdepth 1 -type d -name '*.app' 2>/dev/null | sort)
}

echo "--- Applications (buradan çalıştırın)"
# /Applications (isim wildcard yerine tüm .app — sonra bundle id ile süzülür)
for dir in "/Applications" "${HOME}/Applications"; do
  collect_apps_from_dir "${dir}" '*Lertivaint*.app' 0
  collect_apps_from_dir "${dir}" 'Lertivaint Explorer.app' 0
done
APPLICATIONS_BAD=0
if [[ "${APPS_IN_APPLICATIONS}" -eq 0 ]]; then
  echo "    (yok — bash scripts/mac-explorer-install-to-applications.sh)"
else
  APPS_PATH="/Applications/Lertivaint Explorer.app"
  if [[ -d "${APPS_PATH}" ]]; then
    AMETA="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "${APPS_PATH}/Contents/Info.plist" 2>/dev/null || echo '?')"
    AVER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${APPS_PATH}/Contents/Info.plist" 2>/dev/null || echo '?')"
    if [[ "${AMETA}" == "${LEGACY_BUNDLE_ID}" ]] || [[ "${AVER}" != "${CARGO_VER}" ]]; then
      echo ""
      echo "HATA: /Applications yanlış sürüm (bundle=${AMETA} v${AVER}) — macOS bunu open -a ile açar."
      echo "  bash scripts/mac-explorer-install-to-applications.sh"
      echo "  (Eski hata: cp '/Volumes/Lertivaint Explorer/...' → 0.0.15; doğru: pack/ veya Explorer 18+ mount)"
      APPLICATIONS_BAD=1
    fi
  fi
fi
echo ""
echo "--- yerel pack/ veya target bundle"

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
  collect_apps_from_dir "${dir}" '*' 0
done

echo ""
if [[ "${MAC_DIAGNOSE_SCAN_VOLUMES:-0}" == "1" ]]; then
  echo "--- açık DMG (/Volumes) — MAC_DIAGNOSE_VOLUME_MAX=${VOLUME_SCAN_MAX}"
  for vol in /Volumes/*; do
    [[ -d "${vol}" ]] || continue
    [[ "${vol}" == *Lertivaint* ]] || continue
    collect_apps_from_dir "${vol}" '*Lertivaint*.app' 1
  done
else
  VOL_N="$(find /Volumes -maxdepth 1 -type d -name 'Lertivaint Explorer*' 2>/dev/null | wc -l | tr -d ' ')"
  if [[ "${VOL_N}" != "0" ]]; then
    echo "UYARI: ${VOL_N} açık Lertivaint DMG — çoğu eski sürüm. Eşleşmek için:"
    echo "  hdiutil detach '/Volumes/Lertivaint Explorer' ...  (hepsini kapatın)"
    echo "  Son DMG → Applications → oradan açın"
    echo "  Tüm mount'ları listelemek: MAC_DIAGNOSE_SCAN_VOLUMES=1 bash scripts/diagnose-mac-installed-explorer.sh"
  fi
fi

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
echo "Hızlı gömülü UI: bash scripts/mac-explorer-quick-strings.sh"
echo "Trace (v0.0.27+): bash scripts/mac-explorer-launch-trace.sh"
echo "Web Inspector'da (terminalde DEĞİL): invoke('shell_build_identity') veya v0.0.27+ shell_runtime_diag"
if [[ -x "${ROOT}/scripts/mac-explorer-runtime-probe.sh" ]]; then
  echo "Derin probe: bash scripts/mac-explorer-runtime-probe.sh"
fi
if [[ "${APPLICATIONS_BAD:-0}" -eq 1 ]]; then
  exit 4
fi