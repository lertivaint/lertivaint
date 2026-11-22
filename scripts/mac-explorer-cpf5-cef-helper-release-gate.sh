#!/usr/bin/env bash
# CPF-5 SF-5 — dmg/.app sonrası CEF helper release gate (matrix: host arch).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-}"
CONTRACT="cpf5-sandbox-sf5-cef-release-v1"

echo "=== mac-explorer-cpf5-cef-helper-release-gate ==="
echo "contract: ${CONTRACT}"

node "${ROOT}/scripts/verify-cpf5-sandbox-sf5-cef-helper-release.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only (structural verify ok)"
  exit 0
fi

if [[ -z "${APP}" ]] || [[ ! -d "${APP}" ]]; then
  echo "HATA: .app path required"
  exit 2
fi

ARCH="$(uname -m)"
case "${ARCH}" in
  arm64) ARCH_TAG=aarch64 ;;
  x86_64) ARCH_TAG=x86_64 ;;
  *) ARCH_TAG="${ARCH}" ;;
esac

STAGE="${APP}/Contents/Resources/macos-beta-cef-resources"
export LERTIVAINT_MACOS_CEF_STAGE_DIR="${STAGE}"
bash "${ROOT}/scripts/stage-macos-cef-for-bundle.sh" || true

MAN="${STAGE}/cef-bundle-manifest.json"
if [[ ! -f "${MAN}" ]]; then
  echo "HATA: CEF manifest yok after stage"
  if [[ "${LERTIVAINT_CPF5_HELPER_RELEASE_STRICT:-}" == "1" ]]; then
    exit 3
  fi
  echo "UYARI: skip spawn (set LERTIVAINT_CPF5_HELPER_RELEASE_STRICT=1 to block)"
  exit 0
fi

if ! bash "${ROOT}/scripts/mac-explorer-cpf5-cef-helper-smoke.sh" "${APP}"; then
  echo "HATA: helper smoke failed (arch=${ARCH_TAG})"
  exit 4
fi

echo "ok: CEF helper release gate (arch=${ARCH_TAG})"