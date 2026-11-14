#!/usr/bin/env bash
# R3 ön koşullar — cmake, CLT, rust, node.
set -euo pipefail

missing=()

# Homebrew / CMake.app (Big Sur’da PATH’te olmayabilir)
if ! command -v cmake &>/dev/null; then
  for extra in /Applications/CMake.app/Contents/bin /usr/local/bin /opt/homebrew/bin; do
    if [[ -x "$extra/cmake" ]]; then
      export PATH="$extra:$PATH"
      break
    fi
  done
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-r3-deps] macOS gerekli"
  exit 1
fi

if [[ -n "${LERTIVAINT_CEF_ROOT:-}" ]]; then
  if [[ "$LERTIVAINT_CEF_ROOT" == *".ssh"* ]] || [[ -f "$LERTIVAINT_CEF_ROOT" && ! -d "$LERTIVAINT_CEF_ROOT" ]]; then
    echo "[mac-r3-deps] HATA: LERTIVAINT_CEF_ROOT yanlış (CEF klasörü değil): $LERTIVAINT_CEF_ROOT"
    echo "  unset LERTIVAINT_CEF_ROOT"
    echo "  Varsayılan: ~/lertivaint/third_party/cef (pipeline indirir)"
    exit 1
  fi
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
    if pgrep -f 'brew.rb install cmake' >/dev/null 2>&1; then
      echo "CMake: Homebrew hâlâ cmake kuruyor (arka planda). Bitene kadar bekleyin."
      echo "  İzleme: ps aux | grep '[b]rew.rb install cmake'"
      echo "  Bittiğinde: cmake --version"
      exit 1
    fi
    if [[ ! -d /Applications/CMake.app ]]; then
      echo ""
      echo "CMake.app Applications'ta YOK — önce .dmg kurun (PATH tek başına yetmez)."
      echo "  ./scripts/mac-cmake-status.sh"
    else
      echo ""
      echo "CMake.app var ama PATH'te değil:"
      echo '  export PATH="/Applications/CMake.app/Contents/bin:$PATH"'
    fi
    echo ""
    echo "  Detay: ./scripts/mac-cmake-status.sh"
  fi
  if [[ " ${missing[*]} " == *" cargo "* ]]; then
    echo "Rust:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  fi
  exit 1
fi

echo "[mac-r3-deps] ok (cmake $(cmake --version | head -1), node $(node -v), $(rustc --version))"