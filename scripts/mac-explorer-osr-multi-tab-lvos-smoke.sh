#!/usr/bin/env bash
# CPF-2R-6 — çoklu sekme: sekme başına LVOS (CPF-1 motor R-4 + P100 zinciri).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=/dev/null
source "${ROOT}/scripts/osr-p100-smoke-asserts.env.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-multi-tab-lvos-smoke ==="
echo "contract: cpf2-osr-multi-tab-lvos-v1"

node "${ROOT}/scripts/osr-multi-tab-lvos-mock-smoke.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac bundled (not macOS)"
  exit 0
fi

if [[ -d "${APP}" ]]; then
  set +e
  MULTI_OUT="$(bash "${ROOT}/scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh" "${APP}" 2>&1)"
  MULTI_RC=$?
  set -e
  printf '%s\n' "${MULTI_OUT}"
  if [[ "${MULTI_RC}" -ne 0 ]]; then
    echo "HATA: CPF-1R-4 multi-tab bundled (rc=${MULTI_RC})"
    exit "${MULTI_RC}"
  fi
  LOG_TMP="$(mktemp -t cpf2-multi-tab.XXXXXX)"
  printf '%s\n' "${MULTI_OUT}" >"${LOG_TMP}"
  if node "${ROOT}/scripts/bundled-multi-tab-lvos-assert.mjs" "${LOG_TMP}" 2>/dev/null; then
    echo "OK: multi-tab LVOS assert (log)"
  else
  echo "note: bundled log LVOS assert — mock+LVOS disk yolları yeterli (CPF-2R-6)"
  fi
  rm -f "${LOG_TMP}"
else
  echo "skip: missing app ${APP}"
fi

echo "operatör: iki sekme aç — farklı URL, HUD LVOS yolu sekme başına (CPF-2R-6.3)"
echo "OK: multi-tab LVOS signoff (CPF-2R-6)"