#!/usr/bin/env bash
# Golden/bundled renderer smoke — GUI açıkken ikinci CEF motoru GUI'de "renderer exited" üretir.
set -euo pipefail

if [[ "$(uname -s)" != "Darwin" ]]; then
  return 0 2>/dev/null || exit 0
fi

if ! pgrep -xq "Lertivaint Explorer" 2>/dev/null; then
  return 0 2>/dev/null || exit 0
fi

if [[ "${LERTIVAINT_ALLOW_CONCURRENT_SMOKE:-0}" == "1" ]]; then
  echo "[smoke-preflight] UYARI: Explorer açık — concurrent smoke (GUI banner riski)"
  return 0 2>/dev/null || exit 0
fi

echo "[smoke-preflight] HATA: Lertivaint Explorer çalışıyor."
echo "  Explorer'ı tam kapatın (⌘Q) — Terminal smoke ikinci CEF motoru başlatır."
echo "  GUI'de: renderer exited without navigation_committed"
echo "  Bilerek: LERTIVAINT_ALLOW_CONCURRENT_SMOKE=1"
return 8 2>/dev/null || exit 8