#!/usr/bin/env bash
# Madde 5 — nav meta guard %100 (cross-tab stale, committed tab, deferred meta).
#
#   bash scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-madde5-nav-meta-guard-100-v1"
APP="${LERTIVAINT_EXPLORER_APP:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_MADDE5_STRICT:-0}"
STAMP_NAME="mac-madde5-nav-meta-guard-100.ok"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
SYNC_JSON="${SUPPORT}/explorer-osr-tab-sync.json"
INPUT_JSON="${SUPPORT}/explorer-osr-last-input.json"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h | --help)
      sed -n '1,5p' "$0"
      exit 0
      ;;
    *.app) APP="${arg}" ;;
  esac
done

echo "BEGIN_AGENT_MADDE5_REPORT"
echo "=== mac-explorer-madde5-nav-meta-guard-100-field (${CONTRACT}) ==="
echo "madde: 5 (nav meta guard #1354+)"
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"
echo "app: ${APP}"

if [[ "${CHECK}" -eq 1 ]]; then
  LERTIVAINT_MADDE5_FIELD_CHECK=1 node "${ROOT}/scripts/verify-mac-explorer-madde5-nav-meta-guard-100.mjs"
else
  node "${ROOT}/scripts/verify-mac-explorer-madde5-nav-meta-guard-100.mjs"
fi

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "Önkoşul: Madde 1–4 stamp. Explorer açık, Google/commit yeşil."
  echo "  bash scripts/mac-explorer-osr-input-diagnose.sh"
  echo "  LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash scripts/mac-explorer-faz2-tab-race-field.sh --check"
  echo "  bash scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp"
  echo "verdict: PENDING_FIELD"
  echo "END_AGENT_MADDE5_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_MADDE5_REPORT"
  exit 0
fi

FAIL=0
fail() {
  echo "FAIL: $*"
  FAIL=1
}

for stamp in mac-madde1-three-layer-100.ok mac-madde2-tab-race-100.ok mac-madde3-fluidity-truth-100.ok mac-madde4-distribution-wave-100.ok; do
  if [[ ! -f "${SUPPORT}/${stamp}" ]]; then
    fail "eksik ${stamp}"
  else
    echo "OK: ${stamp}"
  fi
done

if [[ -f "${NAV_JSON}" ]] && grep -q 'deferred-navigate-in-progress' "${NAV_JSON}" 2>/dev/null; then
  fail "deferred-navigate-in-progress aktif"
fi

if [[ ! -f "${NAV_JSON}" ]]; then
  fail "eksik ${NAV_JSON}"
else
  node -e "
const n=require(process.argv[1]);
if(n.ok!==true) process.exit(2);
console.log('OK: last nav ok url='+(n.url||'?').slice(0,56));
" "${NAV_JSON}" || fail "last nav not ok"
fi

if [[ ! -f "${SYNC_JSON}" ]]; then
  fail "eksik ${SYNC_JSON}"
else
  node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
if(j.field_signoff_ready!==true) process.exit(2);
const activeOk=j.active_matches_committed!==false;
if(!activeOk) process.exit(3);
console.log('OK: tab sync active_matches_committed field_signoff_ready');
" "${SYNC_JSON}" || fail "tab sync meta rubric (active/committed/signoff)"
fi

if [[ -f "${INPUT_JSON}" ]]; then
  node -e "
const inp=require(process.argv[1]);
const sync=require(process.argv[2]);
if(inp.rejected || inp.accepted===false) process.exit(2);
const tab=inp.tab_id;
const active=sync.active_tab_id??sync.committed_tab_id;
if(tab!=null && active!=null && tab!==active) process.exit(3);
console.log('OK: last input tab_id aligns with active ('+tab+')');
" "${INPUT_JSON}" "${SYNC_JSON}" 2>/dev/null || fail "stale cross-tab input (last-input vs active)"
fi

if ! LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash "${ROOT}/scripts/mac-explorer-faz2-tab-race-field.sh" --check; then
  fail "Faz 2 strict (meta guard)"
fi

WAVE_REPO="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
if [[ -f "${NAV_JSON}" ]]; then
  NAV_WAVE="$(node -e "console.log(require(process.argv[1]).shell_fix_wave||'');" "${NAV_JSON}")"
  if [[ -n "${WAVE_REPO}" && "${NAV_WAVE}" != "${WAVE_REPO}" ]]; then
    fail "nav wave ${NAV_WAVE} ≠ repo ${WAVE_REPO}"
  else
    echo "OK: nav wave aligned (${NAV_WAVE})"
  fi
fi

if [[ "${STRICT}" == "1" ]]; then
  # grep -q closes the pipe early; with pipefail the baseline writer can SIGPIPE (exit 141).
  set +o pipefail
  baseline_out="$(bash "${ROOT}/scripts/mac-explorer-field-baseline.sh" "${APP}" 2>&1)" || true
  set -o pipefail
  if ! printf '%s\n' "${baseline_out}" | grep -q '^verdict: ALIGNED'; then
    fail "STRICT: baseline ALIGNED"
  else
    echo "OK: baseline ALIGNED (strict)"
  fi
fi

if [[ "${FAIL}" -eq 1 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_MADDE5_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 2; fi
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "madde5_completeness_percent: 100"
echo "END_AGENT_MADDE5_REPORT"
exit 0