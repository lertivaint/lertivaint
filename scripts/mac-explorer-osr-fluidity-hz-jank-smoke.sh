#!/usr/bin/env bash
# CPF-3R-0 — paint_tick Hz + jank bütçesi (Intel bundled + fluidity status notu).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
# shellcheck source=/dev/null
source "${ROOT}/scripts/osr-p100-smoke-asserts.env.sh"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-osr-fluidity-hz-jank-smoke ==="
echo "contract: cpf3-fluidity-hz-jank-v1"
echo "note: bundled smoke can take 2–8 min; cargo compile longer on first run."

node "${ROOT}/scripts/osr-fluidity-hz-jank-mock-smoke.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  echo "bundled: starting mac-explorer-bundled-renderer-smoke (${APP})…"
  export LERTIVAINT_SMOKE_ASSERT_PAINT_TICK=1
  set +e
  BUNDLE_OUT="$(bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" 2>&1)"
  BUNDLE_RC=$?
  set -e
  printf '%s\n' "${BUNDLE_OUT}" | tail -n 25
  if [[ "${BUNDLE_RC}" -ne 0 ]]; then
    echo "HATA: bundled paint_tick (rc=${BUNDLE_RC})"
    exit "${BUNDLE_RC}"
  fi
  LOG_TMP="$(mktemp -t cpf3-fluidity.XXXXXX)"
  printf '%s\n' "${BUNDLE_OUT}" >"${LOG_TMP}"
  node "${ROOT}/scripts/bundled-fluidity-paint-tick-assert.mjs" "${LOG_TMP}" ok
  rm -f "${LOG_TMP}"
  echo "operatör: Web Inspector → await invoke('shell_osr_fluidity_status') (CPF-3R-0.3)"
fi

node "${ROOT}/scripts/verify-cpf3-fluidity-100-r1.mjs"
node "${ROOT}/scripts/verify-cpf3-fluidity-100-r2.mjs"

echo "OK: fluidity Hz/jank signoff (CPF-3R-0)"