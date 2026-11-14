#!/usr/bin/env bash
# Big Sur — cmake nerede? (kurulum rehberi)
set -euo pipefail

echo "=== mac-cmake-status ==="

check() {
  if [[ -x "$1" ]]; then
    echo "OK  $1"
    "$1" --version | head -1
    return 0
  fi
  echo "—   $1 (yok)"
  return 1
}

found=0
check /Applications/CMake.app/Contents/bin/cmake && found=1
check /usr/local/bin/cmake && found=1
check /opt/homebrew/bin/cmake && found=1
command -v cmake >/dev/null 2>&1 && { echo "OK  PATH cmake=$(command -v cmake)"; cmake --version | head -1; found=1; }

if [[ "$found" -eq 1 ]]; then
  echo ""
  echo "cmake hazır → ./scripts/mac-r3-deps-check.sh"
  exit 0
fi

echo ""
echo "cmake kurulu değil. Big Sur (Intel) için:"
echo ""
echo "1) CMake .dmg (önerilen, ~5 dk)"
echo "   https://cmake.org/download/"
echo "   macOS universal .dmg → sürükle Applications"
echo "   Sonra:"
echo '   export PATH="/Applications/CMake.app/Contents/bin:$PATH"'
echo "   cmake --version"
echo ""
echo "2) Homebrew (yavaş, kaynak derleme)"
echo "   brew install cmake"
echo "   (Önceki brew öldüyse kilidi temizlemek için: brew install cmake tekrar)"
echo ""
if [[ -d /usr/local/Cellar/cmake ]]; then
  echo "Not: /usr/local/Cellar/cmake var ama cmake PATH'te değil — brew link cmake"
fi
if pgrep -f 'brew.rb install cmake' >/dev/null 2>&1; then
  echo "Uyarı: brew install cmake hâlâ çalışıyor."
fi
exit 1