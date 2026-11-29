#!/usr/bin/env bash
# Madde 1 — üç katmanlı mimari %100 (repo + macOS saha).
#
#   bash scripts/mac-explorer-madde1-three-layer-100-field.sh
#   bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check
#   bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check --stamp
#   LERTIVAINT_MADDE1_STRICT=1 bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-madde1-three-layer-100-v1"
APP="${LERTIVAINT_EXPLORER_APP:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_MADDE1_STRICT:-0}"
STAMP_NAME="mac-madde1-three-layer-100.ok"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h | --help)
      sed -n '1,8p' "$0"
      exit 0
      ;;
    *.app) APP="${arg}" ;;
  esac
done

echo "BEGIN_AGENT_MADDE1_REPORT"
echo "=== mac-explorer-madde1-three-layer-100-field (${CONTRACT}) ==="
echo "madde: 1 (üç katmanlı mimari)"
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"
echo "app: ${APP}"

if [[ "${CHECK}" -eq 1 ]]; then
  LERTIVAINT_MADDE1_FIELD_CHECK=1 node "${ROOT}/scripts/verify-mac-explorer-madde1-three-layer-100.mjs"
else
  node "${ROOT}/scripts/verify-mac-explorer-madde1-three-layer-100.mjs"
fi

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "--- Saha %100 sırası (macOS, Explorer açık) ---"
  echo "  1) bash scripts/mac-explorer-apply-local-build.sh \"${APP}\""
  echo "  2) bash scripts/mac-explorer-field-baseline.sh"
  echo "  3) Faz 2 S1–S8 (fixture) + osr-input-diagnose"
  echo "  4) bash scripts/mac-explorer-faz2-tab-race-field.sh --check --stamp"
  echo "  5) bash scripts/mac-explorer-osr-holistic-program-complete.sh --mac-field \"${APP}\""
  echo "  6) LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1 bash scripts/mac-explorer-osr-strict-three-layer-gate.sh \"${APP}\""
  echo "  7) bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check --stamp"
  echo "verdict: PENDING_FIELD"
  echo "END_AGENT_MADDE1_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: --check requires macOS"
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_MADDE1_REPORT"
  exit 0
fi

FAIL=0
fail() {
  echo "FAIL: $*"
  FAIL=1
}

if [[ ! -f "${SUPPORT}/mac-osr-three-layer-program-signoff.ok" ]]; then
  fail "eksik stamp ${SUPPORT}/mac-osr-three-layer-program-signoff.ok"
else
  echo "OK: stamp mac-osr-three-layer-program-signoff.ok"
fi

FAZ2_STAMP="${SUPPORT}/mac-faz2-tab-race-field.ok"
TAB_SYNC_STAMP="${SUPPORT}/mac-osr-tab-sync-signoff.ok"
if [[ -f "${FAZ2_STAMP}" ]]; then
  echo "OK: stamp mac-faz2-tab-race-field.ok"
elif [[ -f "${TAB_SYNC_STAMP}" ]]; then
  echo "OK: stamp mac-osr-tab-sync-signoff.ok (Faz 2 yerine P4 tab sync)"
else
  fail "eksik Faz2/P4 stamp (mac-faz2-tab-race-field.ok veya mac-osr-tab-sync-signoff.ok)"
fi

RECORD="${SUPPORT}/explorer-osr-three-layer-program-record-last.json"
if [[ ! -f "${RECORD}" ]]; then
  fail "eksik P19 kayıt ${RECORD}"
else
  node -e "
const fs=require('fs');
const r=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
if(r.field_signoff_ready!==true) process.exit(2);
if(r.field_completeness_percent!==100) process.exit(3);
console.log('OK: P19 record completeness=100');
" "${RECORD}" || fail "P19 record incomplete"
fi

if ! LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash "${ROOT}/scripts/mac-explorer-faz2-tab-race-field.sh" --check; then
  fail "Faz 2 strict --check"
fi

if ! bash "${ROOT}/scripts/mac-explorer-osr-strict-three-layer-gate.sh" "${APP}"; then
  fail "strict three-layer gate"
fi

WAVE_REPO="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
if [[ -f "${SUPPORT}/explorer-osr-tab-sync.json" ]]; then
  FIELD_WAVE="$(node -e "const j=require(process.argv[1]);console.log(j.shell_fix_wave||'');" "${SUPPORT}/explorer-osr-tab-sync.json")"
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
  echo "END_AGENT_MADDE1_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 2; fi
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
  if [[ ! -f "${FAZ2_STAMP}" ]] && [[ "${FAIL}" -eq 0 ]]; then
    printf '%s\n' "mac-explorer-faz2-tab-race-v1" > "${FAZ2_STAMP}"
    echo "OK: wrote ${FAZ2_STAMP} (Madde 1 strict Faz2 pass sonrası)"
  fi
fi

echo "verdict: PASS"
echo "madde1_completeness_percent: 100"
echo "END_AGENT_MADDE1_REPORT"
exit 0