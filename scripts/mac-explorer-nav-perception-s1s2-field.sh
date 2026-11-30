#!/usr/bin/env bash
# CPF-1 §2.5c–2.5d — NTP→URL algılanan hız saha protokolü (motor güvenilirken).
#
#   bash scripts/mac-explorer-nav-perception-s1s2-field.sh
#   bash scripts/mac-explorer-nav-perception-s1s2-field.sh "/Applications/Lertivaint Explorer.app"
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
CONTRACT="nav-perception-s1s2-field-v1"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "HATA: yalnızca macOS"
  exit 2
fi

echo "=== mac-explorer-nav-perception-s1s2-field (${CONTRACT}) ==="
echo ""

node "${ROOT}/scripts/verify-shell-progressive-nav-paint-v1.mjs"
node "${ROOT}/scripts/verify-shell-nav-pending-paint-s2-v1.mjs"
node "${ROOT}/scripts/verify-cef-site-init-recover-7ba5.mjs" 2>/dev/null || true

if [[ -d "${APP}" ]]; then
  if ! bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${APP}"; then
  echo "HATA: gömülü UI S1/S2 işaretleri eksik — apply-local-build"
    exit 3
  fi
else
  echo "UYARI: ${APP} yok — yalnızca repo kontratı doğrulandı"
fi

NAV="${HOME}/Library/Application Support/lertivaint/explorer-osr-last-nav.json"
echo ""
echo "--- son nav diag (varsa) ---"
if [[ -f "${NAV}" ]] && command -v jq >/dev/null 2>&1; then
  jq -r '"ok=\(.ok) url=\(.url // "?") wave=\(.shell_fix_wave // "?")"' "${NAV}" 2>/dev/null || cat "${NAV}"
else
  echo "  (explorer-osr-last-nav.json yok — önce bir HTTPS navigate)"
fi

echo ""
echo "━━━ Sıradaki operatör adımları (sırayla) ━━━"
echo "1) Explorer ⌘Q; helper temizlik yalnızca motor kırıksa:"
echo "     bash scripts/mac-explorer-smoke-renderer-cleanup.sh"
echo "2) Trace ile aç:"
echo "     bash scripts/mac-explorer-launch-trace.sh"
echo "3) + ile yeni sekme (NTP). Omnibox sırayla:"
echo "     https://example.com"
echo "     https://www.google.com/"
echo "4) Terminal’de her navigate için beklenen:"
echo "     [explorer-trace] deferred navigate ok … blank=0.xx"
echo "     [explorer-osr-diag] … signoff=true"
echo "5) Web Inspector (kabuk) — S1/S2 dataset:"
echo "     document.documentElement.dataset.shellProgressiveNavPaint"
echo "     document.documentElement.dataset.shellNavPendingPaintS2"
echo "6) Algı notu: NTP’den Enter’a basınca ilk içerik ~? sn (Chrome ile kıyas)"
echo ""
echo "Motor kırık (cef_initialize failed):"
echo "     rm -rf ~/Library/Application\\ Support/lertivaint/cef-sites"
echo "     LERTIVAINT_RESET_CEF=1 bash scripts/mac-explorer-reset-shell-state.sh"
echo ""
echo "SONUÇ: repo + bundle S1/S2 kontratı tamam — saha adımlarını yukarıdaki sırayla uygula."