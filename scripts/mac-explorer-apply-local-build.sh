#!/usr/bin/env bash
# Publish sonrası TEK adım: önbellek + pack → Applications + persist sıfır + aç.
# Tırnak şart: yol "Lertivaint Explorer.app" boşluk içerir.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

DRIVER_ENV="${ROOT}/scripts/mac-explorer-daily-driver.env"
if [[ -f "${DRIVER_ENV}" ]]; then
  echo "[apply-local-build] sourcing ${DRIVER_ENV}"
  set -a
  # shellcheck disable=SC1090
  source "${DRIVER_ENV}"
  set +a
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[apply-local-build] yalnızca macOS"
  exit 1
fi

TRUST_CALL="$(grep -m1 'deferred_navigation_trusted(&nav' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" 2>/dev/null || true)"
if [[ -n "${TRUST_CALL}" && "${TRUST_CALL}" != *'&mut host'* ]]; then
  echo "[apply-local-build] HATA: lib.rs E0308 — önce origin/main alın (git komutunda # yorum kullanmayın):"
  echo "  bash scripts/mac-explorer-pull-main.sh"
  exit 5
fi

PACK="${ROOT}/pack/Lertivaint Explorer.app"
if [[ ! -d "${PACK}" ]]; then
  echo "[apply-local-build] HATA: ${PACK} yok — önce publish çalıştırın."
  exit 3
fi

PIN_UI="${ROOT}/scripts/pin-shell-ui-cache-query.mjs"
if [[ -f "${PIN_UI}" ]]; then
  node "${PIN_UI}" || exit 2
fi

PACK_BIN="${PACK}/Contents/MacOS/explorer-desktop"
PACK_UI="${PACK}/Contents/Resources/_up_/ui/index.html"
UI_QUERY="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"
LIB_QUERY="$(grep -m1 'SHELL_UI_MAIN_CACHE_QUERY:' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" \
  | sed -n 's/.*"\([^"]*\)".*/\1/p' || true)"

if [[ -d "${ROOT}/.git" ]]; then
  if git -C "${ROOT}" fetch origin main 2>/dev/null; then
  ORIGIN_WAVE="$(
    git -C "${ROOT}" show "origin/main:apps/explorer-desktop/src-tauri/src/lib.rs" 2>/dev/null \
      | grep -m1 'SHELL_UI_MAIN_CACHE_QUERY:' \
      | sed -n 's/.*"\([^"]*\)".*/\1/p' || true
  )"
  if [[ -n "${ORIGIN_WAVE}" && -n "${LIB_QUERY}" && "${LIB_QUERY}" != "${ORIGIN_WAVE}" ]]; then
    echo "[apply-local-build] UYARI: yerel dalga (${LIB_QUERY}) ≠ origin/main (${ORIGIN_WAVE})"
    echo "  önce: cd \"${ROOT}\" && git checkout main && git pull --ff-only origin main"
    echo "  (# ile başlayan satır shell yorumu — git komutu değil)"
  fi
  fi
fi

REBUILD="${LERTIVAINT_APPLY_REBUILD:-auto}"
if [[ "${REBUILD}" != "0" ]]; then
  NEED=0
  if [[ -n "${LIB_QUERY}" && -n "${UI_QUERY}" && "${LIB_QUERY}" != "${UI_QUERY}" ]]; then
    echo "[apply-local-build] lib.rs SHELL_UI_MAIN_CACHE_QUERY (${LIB_QUERY}) != index.html (${UI_QUERY}) — rebuild zorunlu"
    NEED=1
  fi
  if [[ -x "${PACK_BIN}" ]]; then
    if ! strings "${PACK_BIN}" 2>/dev/null | grep -Fq "vitrin_latest_release_version"; then
      echo "[apply-local-build] pack ikilisi eski UI (vitrin fetch/CORS) — rebuild zorunlu"
      NEED=1
    fi
    if [[ -n "${LIB_QUERY}" ]] && ! strings "${PACK_BIN}" 2>/dev/null | grep -Fq "main.js?v=${LIB_QUERY}"; then
      echo "[apply-local-build] ikili eski main.js önbellek anahtarı (${LIB_QUERY}) — rebuild zorunlu"
      NEED=1
    fi
  else
    NEED=1
  fi
  if [[ -f "${PACK_UI}" && "${ROOT}/apps/explorer-desktop/ui/index.html" -nt "${PACK_UI}" ]]; then
    echo "[apply-local-build] pack içi gömülü UI eski — rebuild + ui rsync zorunlu"
    NEED=1
  fi
  for src in \
    "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" \
    "${ROOT}/apps/explorer-desktop/ui/main.js" \
    "${ROOT}/apps/explorer-desktop/ui/permissions.html" \
    "${ROOT}/apps/explorer-desktop/ui/chrome-permissions-page.js" \
    "${ROOT}/apps/explorer-desktop/ui/chrome-permissions-page.css" \
    "${ROOT}/apps/explorer-desktop/ui/shell-chrome.js" \
    "${ROOT}/apps/explorer-desktop/ui/shell-actions-registry.js" \
    "${ROOT}/crates/lertiva-core/src/distribution.rs"; do
    if [[ -f "${src}" && "${src}" -nt "${PACK_BIN}" ]]; then
      NEED=1
      break
    fi
  done
  if [[ "${REBUILD}" == "1" ]] || [[ "${NEED}" -eq 1 ]]; then
    echo "[apply-local-build] kaynak pack'ten yeni — cargo build --release -p explorer-desktop"
    touch "${ROOT}/apps/explorer-desktop/ui/main.js" \
      "${ROOT}/apps/explorer-desktop/ui/index.html" \
      "${ROOT}/apps/explorer-desktop/ui/start.html" \
      "${ROOT}/apps/explorer-desktop/ui/ntp-start.js" \
      "${ROOT}/apps/explorer-desktop/ui/shell-chrome.js" \
      "${ROOT}/apps/explorer-desktop/ui/shell-actions-registry.js" \
      "${ROOT}/apps/explorer-desktop/ui/permissions.html" \
      "${ROOT}/apps/explorer-desktop/ui/chrome-permissions-page.js" \
      "${ROOT}/apps/explorer-desktop/ui/chrome-permissions-page.css" \
      "${ROOT}/apps/explorer-desktop/ui/chrome-history-page.js" \
      "${ROOT}/apps/explorer-desktop/ui/chrome-downloads-page.js"
    cargo build --release -p explorer-desktop
    cp "${ROOT}/target/release/explorer-desktop" "${PACK_BIN}"
    chmod +x "${PACK_BIN}"
  fi
fi

SYNC_UI="${ROOT}/scripts/mac-explorer-sync-ui-to-app.sh"
if [[ -x "${SYNC_UI}" ]]; then
  bash "${SYNC_UI}" "${PACK}"
else
  echo "[apply-local-build] UYARI: mac-explorer-sync-ui-to-app.sh yok — gömülü UI güncellenmedi"
fi

if [[ -n "${LIB_QUERY}" && -f "${PACK_UI}" ]]; then
  if ! grep -q "main.js?v=${LIB_QUERY}" "${PACK_UI}"; then
    echo "[apply-local-build] HATA: pack UI main.js?v= dalga uyumsuz (beklenen ${LIB_QUERY})"
    grep 'main.js?v=' "${PACK_UI}" || true
    exit 4
  fi
  if ! grep -q 'id="chrome-overflow-fluidity-flyout"' "${PACK_UI}"; then
    echo "[apply-local-build] HATA: pack UI'da Akıcılık flyout yok — git pull origin main sonra tekrar deneyin"
    exit 4
  fi
fi

if [[ -x "${ROOT}/scripts/mac-explorer-clear-webkit-cache.sh" ]]; then
  bash "${ROOT}/scripts/mac-explorer-clear-webkit-cache.sh"
else
  osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
  pkill -x explorer-desktop 2>/dev/null || true
fi

CEF_RES="${PACK}/Contents/Resources/macos-beta-cef-resources"
if [[ -d "${CEF_RES}" ]] && [[ -f "${ROOT}/scripts/fix-macos-bundled-cef-rpath.sh" ]]; then
  bash "${ROOT}/scripts/fix-macos-bundled-cef-rpath.sh" "${CEF_RES}"
fi

TARGET="/Applications/Lertivaint Explorer.app"
if [[ -x "${ROOT}/scripts/mac-explorer-install-to-applications.sh" ]]; then
  if ! bash "${ROOT}/scripts/mac-explorer-install-to-applications.sh"; then
    echo "[apply-local-build] install script başarısız — ditto yedek"
    rm -rf "${TARGET}"
    ditto "${PACK}" "${TARGET}"
    xattr -dr com.apple.quarantine "${TARGET}" 2>/dev/null || true
  fi
else
  rm -rf "${TARGET}"
  ditto "${PACK}" "${TARGET}"
  xattr -dr com.apple.quarantine "${TARGET}" 2>/dev/null || true
fi

if [[ -x "${ROOT}/scripts/mac-explorer-reset-shell-state.sh" ]]; then
  bash "${ROOT}/scripts/mac-explorer-reset-shell-state.sh"
fi

PERSIST="${HOME}/Library/Application Support/lertivaint/profiles/default/shell-state.json"
python3 - <<'PY' "${PERSIST}"
import json, os, sys
path = sys.argv[1]
os.makedirs(os.path.dirname(path), exist_ok=True)
data = {}
if os.path.isfile(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
data.setdefault("shell_settings", {})["production_sandbox_enabled"] = False
with open(path, "w", encoding="utf-8") as f:
    json.dump(data, f, indent=2)
    f.write("\n")
print("[apply-local-build] persist production_sandbox_enabled=false")
PY

VER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "/Applications/Lertivaint Explorer.app/Contents/Info.plist")"
BID="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "/Applications/Lertivaint Explorer.app/Contents/Info.plist")"
echo ""
echo "[apply-local-build] kurulu: ${BID} v${VER}"
echo "[apply-local-build] açılıyor (günlük sürücü env — üretim sandbox kapalı)…"
if [[ -n "${LERTIVAINT_BING_PC:-}" || -n "${LERTIVAINT_SEARCH_REVENUE_ENABLED:-}" ]]; then
  echo "[apply-local-build] not: open -a ortam aktarmaz; arama env için doğrudan ikili:"
  echo "  \"${TARGET}/Contents/MacOS/explorer-desktop\""
fi
bash "${ROOT}/scripts/mac-explorer-open-daily-driver.sh" "${TARGET}"
CHANNEL="$(/usr/libexec/PlistBuddy -c 'Print :LSEnvironment:LERTIVAINT_RELEASE_CHANNEL' "/Applications/Lertivaint Explorer.app/Contents/Info.plist" 2>/dev/null || echo beta)"
if [[ "${CHANNEL}" == "stable" ]]; then
  echo "Beklenen şerit: Premium · v${VER} · (wave ribbon)"
else
  echo "Beklenen şerit: Beta (unsigned) · v${VER} · (wave ribbon — developer surface kapalıyken gizli)"
fi
echo "Sekmelerde × ve + ile 2. sekme — olmazsa Web Inspector Konsol (zsh değil)."

if [[ -x "${ROOT}/scripts/mac-explorer-quick-strings.sh" ]]; then
  if ! bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${TARGET}"; then
    echo "[apply-local-build] HATA: Applications ikilisi hâlâ eski gömülü UI"
    exit 4
  fi
fi

APP_UI="${TARGET}/Contents/Resources/_up_/ui/index.html"
if [[ -f "${APP_UI}" ]]; then
  echo ""
  echo "[apply-local-build] dalga doğrula (Applications bundle UI):"
  echo "  grep 'main.js?v=' \"${APP_UI}\""
  grep 'main.js?v=' "${APP_UI}" || true
  if [[ -n "${LIB_QUERY}" ]]; then
    if ! grep -q "main.js?v=${LIB_QUERY}" "${APP_UI}"; then
      echo "[apply-local-build] HATA: Applications bundle UI dalga hâlâ eski"
      exit 4
    fi
    if ! grep -q 'id="chrome-overflow-fluidity-flyout"' "${APP_UI}"; then
      echo "[apply-local-build] HATA: Applications bundle'da Akıcılık menüsü yok"
      exit 4
    fi
  fi
fi