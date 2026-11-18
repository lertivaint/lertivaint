#!/usr/bin/env bash
# Playwright toolbar smoke bu ortamda çalışır mı? (exit 0 = evet, 1 = atla)
set -euo pipefail

if [[ "${SKIP_EXPLORER_PLAYWRIGHT:-}" == "1" ]]; then
  echo "[playwright-smoke] atlanıyor: SKIP_EXPLORER_PLAYWRIGHT=1" >&2
  exit 1
fi

if [[ "$(uname -s)" == "Darwin" ]]; then
  ver=$(sw_vers -productVersion 2>/dev/null || true)
  major="${ver%%.*}"
  if [[ -n "${major}" && "${major}" -le 11 ]]; then
    echo "[playwright-smoke] atlanıyor: macOS ${ver} (Big Sur ve altı) — Playwright chromium yok; CI (Linux) zorunlu" >&2
    exit 1
  fi
fi

if ! command -v npx >/dev/null 2>&1; then
  echo "[playwright-smoke] atlanıyor: npx yok" >&2
  exit 1
fi

exit 0