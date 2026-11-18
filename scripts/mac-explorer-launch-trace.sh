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
echo "=== mac-explorer-launch-trace ==="
echo "ikili: ${BIN}"
echo "sürüm (kaynak ağacı): ${CARGO_VER}"
echo ""
if [[ "${CARGO_VER}" == "0.0.26" ]]; then
  echo "NOT: LERTIVAINT_EXPLORER_TRACE yalnızca v0.0.27+ ikilide vardır (#828 / main merge sonrası)."
  echo "     Şimdilik + tıklayıp davranışı gözlemleyin; merge sonrası burada [explorer-trace] new_tab görünür."
  echo ""
fi
echo "Uygulama bu Terminal'den açılıyor — + ile yeni sekme deneyin."
echo "Çıkış: Cmd+Q (bu pencerede [explorer-trace] satırları görünür, v0.0.27+)."
echo ""
echo "── Web Inspector (SAFARI menü → Geliştirici → Web Inspector → Konsol; zsh DEĞİL)"
echo "  await window.__TAURI__.core.invoke('shell_runtime_diag')"
echo "  await window.__TAURI__.core.invoke('shell_tab_probe_new')"
echo ""

export LERTIVAINT_EXPLORER_TRACE=1
export LERTIVAINT_SHELL_TAB_PROBE=1
exec "${BIN}"