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
rm -f "${SHM_DIR}/lertivaint-osr-"*.bgra 2>/dev/null || true

if [[ "${LERTIVAINT_RESET_CEF_SITES:-0}" == "1" ]]; then
  CEF_SITES="${HOME}/Library/Application Support/lertivaint/cef-sites"
  if [[ -d "${CEF_SITES}" ]]; then
    rm -rf "${CEF_SITES}"
    echo "[smoke-renderer-cleanup] removed ${CEF_SITES}"
  fi
fi

sleep 1