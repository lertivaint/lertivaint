#!/usr/bin/env bash
# R3 — oturum PATH (CMake.app; kaynak: source scripts/mac-r3-env.sh)
set -euo pipefail

for extra in \
  /Applications/CMake.app/Contents/bin \
  /usr/local/bin \
  /opt/homebrew/bin; do
  if [[ -x "${extra}/cmake" ]]; then
    export PATH="${extra}:$PATH"
    break
  fi
done

if command -v cmake &>/dev/null; then
  echo "[mac-r3-env] cmake=$(command -v cmake) ($(cmake --version | head -1))"
else
  echo "[mac-r3-env] cmake yok — önce kurun:"
  echo "  bash scripts/mac-cmake-status.sh"
  return 1 2>/dev/null || exit 1
fi