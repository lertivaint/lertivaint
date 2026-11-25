#!/usr/bin/env bash
# Bundled renderer IPC smoke — CEF helper / LVOS kalıntısı (golden URL zinciri).
set -euo pipefail

if [[ "${LERTIVAINT_SKIP_SMOKE_RENDERER_CLEANUP:-}" == "1" ]]; then
  exit 0
fi

pkill -f "explorer-renderer" 2>/dev/null || true
pkill -f "Lertivaint Explorer Renderer Helper" 2>/dev/null || true
pkill -f "Lertivaint Explorer Renderer" 2>/dev/null || true
pkill -f "Lertivaint Explorer Helper" 2>/dev/null || true

SHM_DIR="${HOME}/Library/Application Support/lertivaint/osr-shm"
rm -f "${SHM_DIR}/lertivaint-osr-1.bgra" 2>/dev/null || true

sleep 1