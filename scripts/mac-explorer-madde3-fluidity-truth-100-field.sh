#!/usr/bin/env bash
# Madde 3 — CPF-3 performans vs doğruluk %100 (Faz 4 Hz + paste unified truth).
#
#   bash scripts/mac-explorer-madde3-fluidity-truth-100-field.sh --check --stamp
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-madde3-fluidity-truth-100-v1"
STRICT="${LERTIVAINT_MADDE3_STRICT:-0}"
STAMP_NAME="mac-madde3-fluidity-truth-100.ok"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
STATUS_JSON="${SUPPORT}/cpf3-fluidity-status-last.json"
FAZ4_STAMP="${SUPPORT}/mac-faz4-cpf3-fluidity-field.ok"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h | --help)
      sed -n '1,6p' "$0"
      exit 0
      ;;
  esac
done

INTEL_MIN="$(node -e "console.log(JSON.parse(require('fs').readFileSync('${ROOT}/testdata/osr/mac-explorer-madde3-fluidity-truth-100-fixture.json','utf8')).intel_min_fused_hz)")"

echo "BEGIN_AGENT_MADDE3_REPORT"
echo "=== mac-explorer-madde3-fluidity-truth-100-field (${CONTRACT}) ==="
echo "madde: 3 (CPF-3 performans vs doğruluk)"
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"

if [[ "${CHECK}" -eq 1 ]]; then
  LERTIVAINT_MADDE3_FIELD_CHECK=1 node "${ROOT}/scripts/verify-mac-explorer-madde3-fluidity-truth-100.mjs"
else
  node "${ROOT}/scripts/verify-mac-explorer-madde3-fluidity-truth-100.mjs"
fi

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "--- Saha (Madde 2 tamam, Explorer açık) ---"
  echo "  1) F2 scroll + Hub Akıcılık → cpf3-fluidity-status-last.json"
  echo "  2) bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh --check --stamp"
  echo "  3) bash scripts/mac-explorer-intel-paste-report.sh --refresh  (§4 unified Hz)"
  echo "  4) bash scripts/mac-explorer-madde3-fluidity-truth-100-field.sh --check --stamp"
  echo "  Tam CPF-3 program (isteğe bağlı): bash scripts/mac-explorer-cpf3-field-100-signoff.sh"
  echo "verdict: PENDING_FIELD"
  echo "END_AGENT_MADDE3_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_MADDE3_REPORT"
  exit 0
fi

FAIL=0
fail() {
  echo "FAIL: $*"
  FAIL=1
}

if [[ ! -f "${SUPPORT}/mac-madde2-tab-race-100.ok" ]]; then
  fail "eksik mac-madde2-tab-race-100.ok"
else
  echo "OK: prerequisite mac-madde2-tab-race-100.ok"
fi

if ! bash "${ROOT}/scripts/mac-explorer-faz4-cpf3-fluidity-field.sh" --check; then
  fail "Faz 4 fluidity --check"
fi

if [[ ! -f "${FAZ4_STAMP}" ]]; then
  fail "eksik ${FAZ4_STAMP} — faz4 --check --stamp"
else
  echo "OK: stamp mac-faz4-cpf3-fluidity-field.ok"
fi

if [[ ! -f "${STATUS_JSON}" ]]; then
  fail "eksik ${STATUS_JSON}"
else
  node -e "
const fs=require('fs');
const min=Number(process.argv[2]);
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const live=Number(j.live_frame_sample_count||0);
const fused=Number(j.fused_hz_estimate||0);
const felt=j.felt_fluidity_estimate_percent;
if(live<2||fused<min) { console.error('Hz gate fail'); process.exit(2); }
console.log('OK: saha truth live_samples='+live+' fused_hz='+fused+' felt='+felt);
" "${STATUS_JSON}" "${INTEL_MIN}" || fail "cpf3-fluidity-status-last.json Hz rubric"
fi

if [[ "${STRICT}" == "1" ]]; then
  SIG="${SUPPORT}/cpf3-fluidity-field-100-signoff-last.json"
  if [[ ! -f "${SIG}" ]]; then
    fail "STRICT: eksik cpf3-fluidity-field-100-signoff-last.json"
  else
    echo "OK: cpf3 field-100 signoff kaydı (strict)"
  fi
fi

if [[ "${FAIL}" -eq 1 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_MADDE3_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 2; fi
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "madde3_completeness_percent: 100"
echo "END_AGENT_MADDE3_REPORT"
exit 0