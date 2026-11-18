#!/usr/bin/env bash
# Big Sur WKWebView — eski main.js önbelleği (main.js?v= yokken yaygın).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CARGO_VER="$(grep '^version' "${ROOT}/apps/explorer-desktop/src-tauri/Cargo.toml" 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
WAVE="$(grep 'EXPLORER_SHELL_FIX_WAVE:' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[clear-webkit-cache] yalnızca macOS"
  exit 1
fi

echo "Explorer süreçleri kapatılıyor…"
osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
pkill -x explorer-desktop 2>/dev/null || true
sleep 1

IDS=(
  com.lertivaint.explorer
  xyz.lertivault.explorer.dev
)
ROOTS=(
  "${HOME}/Library/Caches"
  "${HOME}/Library/WebKit"
  "${HOME}/Library/Saved Application State"
)

removed=0
for id in "${IDS[@]}"; do
  for root in "${ROOTS[@]}"; do
    for path in "${root}/${id}" "${root}/${id}.savedState"; do
      if [[ -e "${path}" ]]; then
        rm -rf "${path}"
        echo "  silindi: ${path}"
        removed=$((removed + 1))
      fi
    done
  done
done

echo ""
if [[ "${removed}" -eq 0 ]]; then
  echo "[clear-webkit-cache] önbellek klasörü yoktu (ilk kurulum olabilir)"
else
  echo "[clear-webkit-cache] ok (${removed} yol)"
fi
echo "Sonra: open -a \"Lertivaint Explorer\""
echo "Şerit: Premium · v0.0.26 · 0.0.26-shell-boot-order ve + sekme deneyin."