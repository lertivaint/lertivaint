#!/usr/bin/env bash
# E1 — short libFuzzer smoke for parse_url + redirect_chain (nightly + cargo-fuzz).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

fuzz_smoke_is_windows() {
  if [ "${RUNNER_OS:-}" = "Windows" ]; then
    return 0
  fi
  case "$(uname -s 2>/dev/null)" in
    MINGW* | MSYS* | CYGWIN*) return 0 ;;
  esac
  return 1
}

echo "[fuzz-smoke] unit redirect tests"
cargo test -p lertiva-net redirect --quiet
cargo test -p lertiva-core ipc_codec --quiet
cargo test -p lertiva-net --test policy_integration production_path --quiet

if fuzz_smoke_is_windows; then
  echo "[fuzz-smoke] skip libFuzzer on Windows (libfuzzer-sys MSan stubs); covered on ubuntu rust.yml"
  exit 0
fi

if ! command -v g++ >/dev/null 2>&1; then
  echo "[fuzz-smoke] g++ (build-essential) required for libFuzzer"
  exit 1
fi
# libfuzzer-sys uses $CXX; default `c++` may be clang without libstdc++ headers on minimal images.
export CC="${CC:-gcc}"
export CXX="${CXX:-g++}"
# rust-lld does not always search gcc's libstdc++.a dir (minimal cloud images).
if [ -z "${LIBRARY_PATH:-}" ] && [ -d /usr/lib/gcc/x86_64-linux-gnu ]; then
  gcc_lib="$(ls -d /usr/lib/gcc/x86_64-linux-gnu/*/ 2>/dev/null | tail -1)"
  if [ -n "$gcc_lib" ]; then
    export LIBRARY_PATH="${gcc_lib%/}"
  fi
fi

if ! command -v cargo-fuzz >/dev/null 2>&1; then
  echo "[fuzz-smoke] installing cargo-fuzz"
  cargo install cargo-fuzz --locked
fi

if ! rustup toolchain list | grep -q '^nightly'; then
  rustup toolchain install nightly --profile minimal
fi

cd "$ROOT/crates/lertiva-net/fuzz"
echo "[fuzz-smoke] parse_url"
cargo +nightly fuzz run parse_url -- -runs=512 -max_total_time=15
echo "[fuzz-smoke] redirect_chain"
cargo +nightly fuzz run redirect_chain -- -runs=512 -max_total_time=15
echo "[fuzz-smoke] OK"
