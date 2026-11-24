#!/usr/bin/env bash
# Terminalden operatör parity JSON — UI tıklaması gerekmez (açılışta Rust yazar).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
BUNDLE="${SUPPORT}/explorer-developer-cursor-bundle-last.json"
DEVTOOLS="${SUPPORT}/cpf8-devtools-status-last.json"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[operator-export-on-boot] yalnızca macOS"
  exit 1
fi

APP="/Applications/Lertivaint Explorer.app"
if [[ ! -d "${APP}" ]]; then
  APP="${ROOT}/pack/Lertivaint Explorer.app"
fi
if [[ ! -d "${APP}" ]]; then
  echo "HATA: Lertivaint Explorer.app yok — önce apply-local-build"
  exit 2
fi

BIN="${APP}/Contents/MacOS/explorer-desktop"
echo "=== mac-explorer-operator-export-on-boot ==="
osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
sleep 1
if [[ -x "${BIN}" ]] && "${BIN}" --export-operator-parity-json 2>/dev/null; then
  echo "(CLI export — GUI açılmadı)"
  BOOT_EPOCH="$(date +%s)"
else
  echo "CLI yok veya başarısız — LERTIVAINT_OPERATOR_EXPORT_ON_BOOT=1 ile GUI açılıyor…"
  BOOT_EPOCH="$(date +%s)"
  export LERTIVAINT_OPERATOR_EXPORT_ON_BOOT=1
  open -a "${APP}"
fi

fresh_pair() {
  [[ -f "${BUNDLE}" ]] && [[ -f "${DEVTOOLS}" ]] || return 1
  local mb md
  mb="$(stat -f "%m" "${BUNDLE}")"
  md="$(stat -f "%m" "${DEVTOOLS}")"
  [[ "${mb}" -ge $((BOOT_EPOCH - 2)) ]] && [[ "${md}" -ge $((BOOT_EPOCH - 2)) ]]
}

deadline=$((SECONDS + 60))
while (( SECONDS < deadline )); do
  if fresh_pair; then
    break
  fi
  sleep 1
done

echo ""
for f in "${BUNDLE}" "${DEVTOOLS}"; do
  if [[ -f "${f}" ]]; then
    stat -f "%Sm %z bytes %N" -t "%Y-%m-%d %H:%M:%S" "${f}"
    jq '{app: .app_version, wave: (.shell_fix_wave // .contract // "—")}' "${f}" 2>/dev/null || true
  else
    echo "EKSIK: ${f}"
  fi
done

if ! fresh_pair; then
  echo ""
  echo "SONUÇ: JSON yazılmadı — bu binary eski olabilir (env desteği yok) veya app açılmadı."
  echo "  bash scripts/mac-explorer-quick-strings.sh \"${APP}\""
  echo "  cd ~/lertivaint && git pull && bash scripts/mac-vitrin-publish-cef-auto.sh"
  echo "  bash scripts/mac-explorer-apply-local-build.sh"
  echo "  bash scripts/mac-explorer-operator-export-on-boot.sh"
  exit 3
fi
echo ""
echo "SONUÇ: ok"