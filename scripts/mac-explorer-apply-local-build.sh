#!/usr/bin/env bash
# Publish sonrası TEK adım: önbellek + pack → Applications + persist sıfır + aç.
# Tırnak şart: yol "Lertivaint Explorer.app" boşluk içerir.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[apply-local-build] yalnızca macOS"
  exit 1
fi

PACK="${ROOT}/pack/Lertivaint Explorer.app"
if [[ ! -d "${PACK}" ]]; then
  echo "[apply-local-build] HATA: ${PACK} yok — önce publish çalıştırın."
  exit 3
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
bash "${ROOT}/scripts/mac-explorer-open-daily-driver.sh" "${TARGET}"
echo "Beklenen şerit: Premium · v${VER} · (wave ribbon)"
echo "Sekmelerde × ve + ile 2. sekme — olmazsa Web Inspector Konsol (zsh değil)."