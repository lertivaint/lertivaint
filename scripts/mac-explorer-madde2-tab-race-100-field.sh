#!/usr/bin/env bash
# Madde 2 — asenkron yarış / P0 %100 (deferred nav, tab race strict, renderer crash triage).
#
#   bash scripts/mac-explorer-madde2-tab-race-100-field.sh
#   bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check
#   bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check --stamp
#   LERTIVAINT_MADDE2_STRICT=1 bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-madde2-tab-race-100-v1"
APP="${LERTIVAINT_EXPLORER_APP:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_MADDE2_STRICT:-0}"
CRASH_HOURS="${LERTIVAINT_MADDE2_CRASH_HOURS:-24}"
STAMP_NAME="mac-madde2-tab-race-100.ok"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
SYNC_JSON="${SUPPORT}/explorer-osr-tab-sync.json"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h | --help)
      sed -n '1,9p' "$0"
      exit 0
      ;;
    *.app) APP="${arg}" ;;
  esac
done

echo "BEGIN_AGENT_MADDE2_REPORT"
echo "=== mac-explorer-madde2-tab-race-100-field (${CONTRACT}) ==="
echo "madde: 2 (asenkron yarış / P0)"
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"
echo "app: ${APP}"

if [[ "${CHECK}" -eq 1 ]]; then
  LERTIVAINT_MADDE2_FIELD_CHECK=1 node "${ROOT}/scripts/verify-mac-explorer-madde2-tab-race-100.mjs"
else
  node "${ROOT}/scripts/verify-mac-explorer-madde2-tab-race-100.mjs"
fi

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "--- Saha %100 sırası (Madde 1 tamam, Explorer açık) ---"
  echo "  0) Önkoşul: mac-madde1-three-layer-100.ok"
  echo "  1) bash scripts/mac-explorer-field-baseline.sh"
  echo "  2) Faz 2 S1–S8 + bash scripts/mac-explorer-osr-input-diagnose.sh"
  echo "  3) LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash scripts/mac-explorer-faz2-tab-race-field.sh --check --stamp"
  echo "  4) bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check --stamp"
  echo "verdict: PENDING_FIELD"
  echo "END_AGENT_MADDE2_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: --check requires macOS"
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_MADDE2_REPORT"
  exit 0
fi

FAIL=0
fail() {
  echo "FAIL: $*"
  FAIL=1
}

MADDE1="${SUPPORT}/mac-madde1-three-layer-100.ok"
if [[ ! -f "${MADDE1}" ]]; then
  fail "eksik önkoşul ${MADDE1} (önce Madde 1 --check --stamp)"
else
  echo "OK: prerequisite mac-madde1-three-layer-100.ok"
fi

if [[ -f "${NAV_JSON}" ]] && grep -q 'deferred-navigate-in-progress' "${NAV_JSON}" 2>/dev/null; then
  fail "deferred navigate aktif (${NAV_JSON})"
elif [[ -f "${NAV_JSON}" ]]; then
  node -e "
const fs=require('fs');
const n=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
if(n.ok!==true) { console.error('last nav ok!=true'); process.exit(2); }
console.log('OK: last nav ok=true url='+(n.url||'?').slice(0,48));
" "${NAV_JSON}" || fail "explorer-osr-last-nav.json not ok"
else
  fail "eksik ${NAV_JSON}"
fi

if ! LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash "${ROOT}/scripts/mac-explorer-faz2-tab-race-field.sh" --check; then
  fail "Faz 2 strict --check"
fi

FAZ2_STAMP="${SUPPORT}/mac-faz2-tab-race-field.ok"
TAB_SYNC_STAMP="${SUPPORT}/mac-osr-tab-sync-signoff.ok"
if [[ -f "${FAZ2_STAMP}" ]]; then
  echo "OK: stamp mac-faz2-tab-race-field.ok"
elif [[ -f "${TAB_SYNC_STAMP}" ]]; then
  echo "OK: stamp mac-osr-tab-sync-signoff.ok (Faz 2 yerine)"
else
  fail "eksik Faz2 stamp (strict geçti ama stamp yok — --check --stamp ile Faz 2 çalıştırın)"
fi

bash "${ROOT}/scripts/mac-explorer-osr-input-diagnose.sh" "${APP}" >/dev/null || true
if [[ -f "${SYNC_JSON}" ]]; then
  node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
if(j.field_signoff_ready!==true) process.exit(2);
console.log('OK: field_signoff_ready=true (tab race rubric)');
" "${SYNC_JSON}" || fail "field_signoff_ready=false (osr-input-diagnose + Faz 2 S1–S8)"
else
  fail "eksik ${SYNC_JSON}"
fi

CRASH_DIR="${HOME}/Library/Logs/DiagnosticReports"
NAV_TS_MS=0
if [[ -f "${NAV_JSON}" ]]; then
  NAV_TS_MS="$(node -e "const n=require(process.argv[1]);console.log(Number(n.ts_unix_ms||n.ts_ms||0));" "${NAV_JSON}" 2>/dev/null || echo 0)"
fi
CRASH_FOUND=0
if [[ -d "${CRASH_DIR}" ]]; then
  while IFS= read -r -d '' f; do
    if grep -qiE 'explorer-renderer|Lertivaint Explorer Renderer|explorer_renderer|SIGSEGV' "${f}" 2>/dev/null; then
      CRASH_MTIME_MS="$(node -e "const fs=require('fs');console.log(Math.floor(fs.statSync(process.argv[1]).mtimeMs));" "${f}")"
      if [[ "${NAV_TS_MS}" -gt 0 && "${CRASH_MTIME_MS}" -gt "${NAV_TS_MS}" ]]; then
        echo "  crash after ok nav: ${f}"
        CRASH_FOUND=1
      elif [[ "${NAV_TS_MS}" -le 0 ]]; then
        echo "  recent crash (nav ts yok): ${f}"
        CRASH_FOUND=1
      fi
    fi
  done < <(find "${CRASH_DIR}" -maxdepth 1 -type f \( -iname '*explorer-renderer*' -o -iname '*Lertivaint*Renderer*' -o -iname '*Renderer*' \) -mmin "-$((CRASH_HOURS * 60))" -print0 2>/dev/null || true)
fi
if [[ "${CRASH_FOUND}" -eq 1 ]]; then
  fail "renderer crash triage (${CRASH_HOURS}h) — tam çıkış, apply-local-build, Faz 2 yeniden"
else
  echo "OK: no renderer crash after last ok nav (${CRASH_HOURS}h scan)"
fi

WAVE_REPO="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
if [[ -f "${SYNC_JSON}" ]]; then
  FIELD_WAVE="$(node -e "const j=require(process.argv[1]);console.log(j.shell_fix_wave||'');" "${SYNC_JSON}")"
  if [[ -n "${WAVE_REPO}" && "${FIELD_WAVE}" != "${WAVE_REPO}" ]]; then
    fail "wave mismatch repo=${WAVE_REPO} field=${FIELD_WAVE}"
  else
    echo "OK: wave aligned (${FIELD_WAVE})"
  fi
else
  fail "explorer-osr-tab-sync.json missing"
fi

if [[ "${FAIL}" -eq 1 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_MADDE2_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 2; fi
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "madde2_completeness_percent: 100"
echo "END_AGENT_MADDE2_REPORT"
exit 0