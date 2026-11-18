#!/usr/bin/env bash
# new_tab izi — stderr bu Terminal'de. `open -a` ortam değişkenini İLETMEZ.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[launch-trace] yalnızca macOS"
  exit 1
fi

pick_app() {
  local candidates=()
  candidates+=("${1:-}")
  candidates+=("/Applications/Lertivaint Explorer.app")
  candidates+=("${HOME}/Applications/Lertivaint Explorer.app")
  candidates+=("${ROOT}/pack/Lertivaint Explorer.app")
  local c
  for c in "${candidates[@]}"; do
    [[ -n "${c}" && -d "${c}" ]] || continue
    local bin="${c}/Contents/MacOS/explorer-desktop"
    [[ -x "${bin}" ]] && { printf '%s\n' "${bin}"; return 0; }
  done
  return 1
}

BIN="$(pick_app "${APP_PATH:-}" || true)"
if [[ -z "${BIN}" ]]; then
  echo "HATA: Lertivaint Explorer.app bulunamadı."
  echo "  DMG → Applications'a sürükle, sonra tekrar:"
  echo "  bash scripts/mac-explorer-launch-trace.sh"
  exit 3
fi

CARGO_VER="$(grep '^version' "${ROOT}/apps/explorer-desktop/src-tauri/Cargo.toml" 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
WANT_WAVE="$(grep 'EXPLORER_SHELL_FIX_WAVE' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" 2>/dev/null | sed 's/.*"\(.*\)".*/\1/' | head -1 || true)"
echo "=== mac-explorer-launch-trace ==="
echo "ikili: ${BIN}"
echo "sürüm (kaynak ağacı): ${CARGO_VER}"
if [[ -n "${WANT_WAVE}" ]]; then
  echo "dalga (kaynak ağacı): ${WANT_WAVE}"
fi
if strings "${BIN}" 2>/dev/null | grep -q "sync_renderer skip ntp"; then
  echo "ikili doğrulama: NTP CEF atlama gömülü (explorer-desktop)"
else
  echo ""
  echo "HATA: Kurulu /Applications ikilisi NTP düzeltmesini İÇERMİYOR."
  echo "  git pull tek başına yetmez — yeniden derleyip Applications'a kurun:"
  echo "  bash scripts/mac-vitrin-publish-cef-auto.sh"
  echo "  (veya: bash scripts/mac-explorer-apply-from-dmg.sh dist/…dmg)"
  echo ""
fi
RENDERER_BIN=""
for r in \
  "$(dirname "${BIN}")/../../Resources/macos-beta-cef-resources/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer" \
  "${ROOT}/pack/Lertivaint Explorer.app/Contents/Resources/macos-beta-cef-resources/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer"; do
  [[ -x "${r}" ]] && RENDERER_BIN="${r}" && break
done
if [[ -n "${RENDERER_BIN}" ]] && strings "${RENDERER_BIN}" 2>/dev/null | grep -q "shell-ntp:cef-skipped"; then
  echo "ikili doğrulama: NTP CEF atlama gömülü (renderer)"
elif [[ -n "${RENDERER_BIN}" ]]; then
  echo "UYARI: Renderer Mach-O eski — mac-vitrin-publish-cef-auto gerekir"
fi
echo ""
if [[ "${CARGO_VER}" == "0.0.26" ]]; then
  echo "NOT: LERTIVAINT_EXPLORER_TRACE yalnızca v0.0.27+ ikilide vardır (#828 / main merge sonrası)."
  echo "     Şimdilik + tıklayıp davranışı gözlemleyin; merge sonrası burada [explorer-trace] new_tab görünür."
  echo ""
fi
echo "Uygulama bu Terminal'den açılıyor — + ile yeni sekme deneyin."
echo "Çıkış: Cmd+Q (bu pencerede [explorer-trace] satırları görünür, v0.0.27+)."
echo ""
echo "Otomatik (bu terminal, ~1 sn içinde):"
echo "  [explorer-tab-probe] startup tabs=2 (was 1) active=2"
echo "  görmüyorsanız yeniden ship veya eski ikili çalışıyor."
echo ""
echo "━━━ UYARI: 'await window.__TAURI__...' satırları ZSH'e YAPIŞTIRMAYIN ━━━"
echo "  (zsh: unknown file attribute: h — JavaScript yalnızca Web Inspector'da çalışır)"
echo ""
echo "HTTPS test: üst OMNIBOX (Google'da arayın veya URL girin) — NTP ortası Git vitrin aramasıdır."
echo "İsteğe bağlı Web Inspector → Kabuk sayfası Konsol:"
echo "  await window.__TAURI__.core.invoke('shell_engine_status')"
echo "  Menü: Geliştirici → Web Inspector (macOS'ta önce Safari Geliştirici menüsünü açın)"
echo ""

export LERTIVAINT_EXPLORER_TRACE=1
export LERTIVAINT_SHELL_TAB_PROBE=1
exec "${BIN}"