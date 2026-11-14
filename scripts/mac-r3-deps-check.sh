#!/usr/bin/env bash
# R3 ön koşullar — cmake, CLT, rust, node.
set -euo pipefail

missing=()

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-r3-deps] macOS gerekli"
  exit 1
fi

if ! xcode-select -p &>/dev/null; then
  echo "[mac-r3-deps] HATA: Xcode Command Line Tools yok."
  echo "  xcode-select --install"
  echo "  Kurulum bitince tekrar deneyin."
  exit 1
fi

for cmd in cmake node cargo curl; do
  if ! command -v "$cmd" &>/dev/null; then
    missing+=("$cmd")
  fi
done

if [[ ${#missing[@]} -gt 0 ]]; then
  echo "[mac-r3-deps] Eksik: ${missing[*]}"
  echo ""
  if [[ " ${missing[*]} " == *" cmake "* ]]; then
    echo "CMake (Big Sur Intel):"
    echo "  brew install cmake"
    echo "  Homebrew yoksa: https://brew.sh → sonra brew install cmake"
    echo "  veya CMake .dmg: https://cmake.org/download/"
  fi
  if [[ " ${missing[*]} " == *" cargo "* ]]; then
    echo "Rust:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  fi
  exit 1
fi

echo "[mac-r3-deps] ok (cmake $(cmake --version | head -1), node $(node -v), $(rustc --version))"