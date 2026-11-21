#!/usr/bin/env bash
# CPF-1R-6 — golden nav turu + helper sayısı tavanı (Mac .app).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
LIMIT="${LERTIVAINT_CPF1_GOLDEN_NAV_LIMIT:-5}"
MAX_DELTA="${LERTIVAINT_CPF1_HELPER_MAX_DELTA:-2}"

echo "=== mac-explorer-cef-motor-memory-soak-smoke ==="
echo "contract: cpf1-motor-memory-soak-v1"
echo "app: ${APP}"
echo "golden_nav_limit: ${LIMIT} (hedef operatör: 50 — LERTIVAINT_CPF1_GOLDEN_NAV_LIMIT=50)"
echo "helper_max_delta: ${MAX_DELTA}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

count_live_helpers() {
  local listing
  listing="$(
    pgrep -fl "[Ll]ertivaint Explorer Renderer Helper" 2>/dev/null || true
  )"
  local n=0
  while IFS= read -r _line; do
    [[ -n "${_line}" ]] && n=$((n + 1))
  done <<<"${listing}"
  echo "${n}"
}

BASELINE_LIVE="$(count_live_helpers)"
PEAK_META=0
PEAK_LIVE="${BASELINE_LIVE}"
FAIL=0
NAV=0

GOLDEN_JSON="${ROOT}/testdata/web-compat/cpf6-golden-live-urls.json"
URLS=()
while IFS= read -r _url; do
  [[ -n "${_url}" ]] && URLS+=("${_url}")
done < <(
  node -e "
    const fs = require('fs');
    const p = process.argv[1];
    const lim = +process.argv[2];
    let u = [];
    try {
      u = JSON.parse(fs.readFileSync(p, 'utf8')).urls || [];
    } catch {
      u = ['https://example.com/', 'https://www.google.com/', 'https://lertivault.xyz/'];
    }
    u.slice(0, lim).forEach((x) => console.log(x));
  " "${GOLDEN_JSON}" "${LIMIT}"
)

SMOKE="${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh"
for url in "${URLS[@]}"; do
  NAV=$((NAV + 1))
  echo "--- nav ${NAV}/${#URLS[@]} ${url}"
  LOG="${TMPDIR:-/tmp}/lertivaint-cpf1-r6-${NAV}-$$.log"
  set +e
  bash "${SMOKE}" "${APP}" "${url}" 2>&1 | tee "${LOG}"
  RC=${PIPESTATUS[0]}
  set -e
  if [[ "${RC}" -ne 0 ]]; then
    echo "HATA: bundled smoke rc=${RC}"
    FAIL=$((FAIL + 1))
    continue
  fi
  HC="$(
    grep -Eo 'helper_count=[0-9]+' "${LOG}" 2>/dev/null | tail -1 | cut -d= -f2 || echo 0
  )"
  HC="${HC:-0}"
  if [[ "${HC}" -gt "${PEAK_META}" ]]; then
    PEAK_META="${HC}"
  fi
  LIVE="$(count_live_helpers)"
  if [[ "${LIVE}" -gt "${PEAK_LIVE}" ]]; then
    PEAK_LIVE="${LIVE}"
  fi
done

echo "baseline_live_helpers=${BASELINE_LIVE} peak_meta=${PEAK_META} peak_live=${PEAK_LIVE}"

if [[ "${FAIL}" -gt 0 ]]; then
  echo "HATA: ${FAIL} bundled nav başarısız"
  exit 4
fi

if [[ "${PEAK_META}" -gt $((BASELINE_LIVE + MAX_DELTA)) ]] \
  || [[ "${PEAK_LIVE}" -gt $((BASELINE_LIVE + MAX_DELTA)) ]]; then
  echo "HATA: helper tavanı aşıldı (≤ başlangıç + ${MAX_DELTA})"
  echo "  runbook: bash scripts/mac-explorer-reset-shell-state.sh"
  exit 6
fi

echo "OK: helper budget (CPF-1R-6)"
echo "operatör idle 30dk RSS: Activity Monitor — Chrome ±25% (tek sekme)"