#!/usr/bin/env bash
# P3.3 — vitrin tamam (0.0.33) sonrası CEF/R3 yolu (Big Sur güvenli).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

VER="$(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/')"
WAVE="$(grep 'EXPLORER_SHELL_FIX_WAVE:' apps/explorer-desktop/src-tauri/src/lib.rs 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1)"

echo "=== P3.3 sonraki adımlar (CEF motor) ==="
echo "Şu an: Explorer v${VER} · ${WAVE}"
echo ""
bash "${ROOT}/scripts/mac-explorer-cef-stage-status.sh" || true
echo ""
echo "P3.2 doğrulandıysa (launch-trace):"
echo "  [explorer-tab-probe] startup tabs=2"
echo ""
echo "1) CMake (şu an blokör — vitrin ship CEF olmadan çalışır, bu normal):"
echo "   bash scripts/mac-cmake-status.sh"
echo "   https://cmake.org/download/ → macOS .dmg → Applications"
echo '   export PATH="/Applications/CMake.app/Contents/bin:$PATH"'
echo "   bash scripts/mac-r3-deps-check.sh"
echo ""
echo "2) CEF pipeline (indir + shim + stage + dmg — uzun sürer, ~2GB disk):"
echo "   bash scripts/mac-r3-cef-pipeline.sh"
echo "   # veya vitrin deploy ile:"
echo "   # export LERTIVAULT_SSH=... LERTIVAULT_PORT=... LERTIVAULT_SSH_IDENTITY=..."
echo "   # bash scripts/mac-vitrin-publish-cef-auto.sh"
echo ""
echo "3) Stage sonrası vitrin ship:"
echo "   bash scripts/mac-vitrin-ship-027-now.sh"
echo ""
echo "4) Beklenen UI: motor banner gizli / CEF hazır; example.com OSR (iframe değil)"
echo "   docs/MAC_R3_CEF_INTEL.md"