#!/usr/bin/env bash
# main merge öncesi de çalışır — gömülü UI işaretleri (WebKit önbellek teşhisi).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[quick-strings] yalnızca macOS"
  exit 1
fi

APP="${1:-${ROOT}/pack/Lertivaint Explorer.app}"
BIN="${APP}/Contents/MacOS/explorer-desktop"
if [[ ! -x "${BIN}" ]]; then
  APP="/Applications/Lertivaint Explorer.app"
  BIN="${APP}/Contents/MacOS/explorer-desktop"
fi
if [[ ! -x "${BIN}" ]]; then
  echo "HATA: explorer-desktop yok — yol verin: bash scripts/mac-explorer-quick-strings.sh '/path/Lertivaint Explorer.app'"
  exit 3
fi

echo "=== mac-explorer-quick-strings ==="
echo "app: ${APP}"
echo ""

probe() {
  local label="$1"
  local needle="$2"
  if strings "${BIN}" 2>/dev/null | grep -Fq "${needle}"; then
    echo "  OK   ${label}"
    return 0
  fi
  echo "  EKSIK ${label} (${needle})"
  return 1
}

FAIL=0
probe "wave 0.0.26-shell-boot-order" "0.0.26-shell-boot-order" || FAIL=1
probe "i18n defer (i18nReady)" "const i18nReady = initI18n()" || FAIL=1
probe "CPF-3 diag boot" "shell-fluidity-diag-boot.js" || FAIL=1
probe "CPF-3 Hz toolbar" "shell-fluidity-diag-toolbar" || FAIL=1
probe "main.js cache (0.0.27+)" "main.js?v=0.0.27-wk-cache-bust" || echo "  (beklenen: 0.0.26 yayınında yok — #828 merge + yeniden publish)"
if strings "${BIN}" 2>/dev/null | grep -Fq 'await initI18n()' && \
   ! strings "${BIN}" 2>/dev/null | grep -Fq 'const i18nReady = initI18n()'; then
  echo "  UYARI: eski main.js (üst düzey await initI18n)"
  FAIL=1
fi

echo ""
echo "ui/index.html pakette yoksa NORMAL (vitrin el paketi — UI ikilide gömülü)."
echo ""
if [[ "${FAIL}" -ne 0 ]]; then
  echo "SONUÇ: Eski gömülü kabuk — yeniden publish + Applications kurulumu."
  exit 2
fi
echo "SONUÇ: 0.0.26 kabuk işaretleri tamam. Hâlâ tek sekme: #828 (0.0.27) + Applications'tan çalıştır."
exit 0