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
WANT_WAVE="$(
  node --input-type=module -e "
    import { readExplorerShellFixWave } from '${ROOT}/scripts/lib/explorer-shell-fix-wave.mjs';
    const w = readExplorerShellFixWave();
    if (w) process.stdout.write(w);
  " 2>/dev/null || true
)"
echo "=== mac-explorer-launch-trace ==="
echo "ikili: ${BIN}"
echo "sürüm (kaynak ağacı): ${CARGO_VER}"
if [[ -n "${WANT_WAVE}" ]]; then
  echo "dalga (kaynak ağacı): ${WANT_WAVE}"
fi
APP_BUNDLE="$(dirname "$(dirname "$(dirname "${BIN}")")")"
UI_MAIN=""
if [[ -n "${WANT_WAVE}" ]]; then
  UI_MAIN="$(find "${APP_BUNDLE}/Contents/Resources" -name 'main.js' -path '*ui/main.js' 2>/dev/null | head -1)"
fi
BIN_WAVE_OK=0
UI_WAVE_OK=0
INDEX_WAVE_OK=0
if [[ -n "${WANT_WAVE}" ]] && strings "${BIN}" 2>/dev/null | grep -Fq "${WANT_WAVE}"; then
  BIN_WAVE_OK=1
  echo "ikili doğrulama: kabuk dalgası ${WANT_WAVE} (explorer-desktop)"
fi
if [[ -n "${WANT_WAVE}" && -n "${UI_MAIN}" ]] && grep -q "${WANT_WAVE}" "${UI_MAIN}" 2>/dev/null; then
  UI_WAVE_OK=1
  echo "UI doğrulama: main.js dalgası ${WANT_WAVE}"
fi
INDEX_HTML=""
if [[ -n "${WANT_WAVE}" ]]; then
  INDEX_HTML="${APP_BUNDLE}/Contents/Resources/_up_/ui/index.html"
  [[ -f "${INDEX_HTML}" ]] || INDEX_HTML="${APP_BUNDLE}/Contents/Resources/ui/index.html"
fi
if [[ -n "${WANT_WAVE}" && -n "${INDEX_HTML}" && -f "${INDEX_HTML}" ]] &&
  grep -q "main.js?v=${WANT_WAVE}" "${INDEX_HTML}" 2>/dev/null; then
  INDEX_WAVE_OK=1
  echo "UI doğrulama: index.html main.js?v=${WANT_WAVE}"
fi
if [[ -n "${WANT_WAVE}" && "${BIN_WAVE_OK}" -eq 0 && "${UI_WAVE_OK}" -eq 0 && "${INDEX_WAVE_OK}" -eq 0 ]]; then
  echo ""
  echo "HATA: Kurulu /Applications dalgası kaynak ağacıyla uyuşmuyor (${WANT_WAVE})."
  echo "  git pull tek başına yetmez — yeniden derleyip Applications'a kurun:"
  echo "  bash scripts/mac-vitrin-publish-cef-auto.sh"
  echo ""
elif [[ "${BIN_WAVE_OK}" -eq 0 && ( "${UI_WAVE_OK}" -eq 1 || "${INDEX_WAVE_OK}" -eq 1 ) ]]; then
  echo "NOT: ikili strings dalgası yok; bundle UI dalgası eşleşiyor — release strip olabilir, ship genelde doğru."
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
echo "HTTPS test: önce omnibox → https://example.com ; sonra google.com"
echo "Terminal'de (v0.0.33-live-osr-pump): [explorer-trace] deferred navigate ok … blank=… satırları"
echo "Smoke ile aynı mach_port_rendezvous stderr burada da görünebilir — ölümcül değil; shim osr-shm yazar."
echo ""
echo "Omnibox sonrası siyah ekran:"
echo "  Web Inspector → await window.__TAURI__.core.invoke('shell_active_osr_shm_probe')"
echo "  Kapatıp: bash scripts/mac-explorer-live-osr-probe.sh"
echo "İsteğe bağlı Web Inspector → Kabuk sayfası Konsol:"
echo "  await window.__TAURI__.core.invoke('shell_engine_status')"
echo "  Menü: Geliştirici → Web Inspector (macOS'ta önce Safari Geliştirici menüsünü açın)"
echo ""

export LERTIVAINT_EXPLORER_TRACE=1
export LERTIVAINT_SHELL_TAB_PROBE=1
exec "${BIN}"