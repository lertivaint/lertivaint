#!/usr/bin/env bash
# Faz 4 — CPF-3 fluidity saha (dual view: paste §4 vs signoff export).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz4-cpf3-fluidity-v1"
STATUS_JSON="${HOME}/Library/Application Support/lertivaint/cpf3-fluidity-status-last.json"
STAMP_NAME="mac-faz4-cpf3-fluidity-field.ok"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz4-cpf3-fluidity-field.sh [--check] [--stamp]"
      exit 0
      ;;
  esac
done

INTEL_MIN="$(node -e "console.log(JSON.parse(require('fs').readFileSync('${ROOT}/testdata/osr/mac-explorer-faz4-cpf3-fluidity-fixture.json','utf8')).intel_min_fused_hz)")"

echo "BEGIN_AGENT_FAZ4_REPORT"
echo "=== mac-explorer-faz4-cpf3-fluidity-field (${CONTRACT}) ==="
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
node "${ROOT}/scripts/verify-mac-explorer-faz4-cpf3-fluidity.mjs"

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
for (const s of j.scenarios) {
  console.log('  '+s.id+': '+s.title);
  console.log('      '+s.steps);
}
" "${ROOT}/testdata/osr/mac-explorer-faz4-cpf3-fluidity-fixture.json"
  echo ""
  echo "Dual view: paste §4 pct=null günlük modda normal; Faz 4 --check saha Hz dosyasına bakar."
  echo "verdict: PENDING_MANUAL"
  echo "END_AGENT_FAZ4_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ4_REPORT"
  exit 0
fi

if [[ ! -f "${STATUS_JSON}" ]]; then
  echo "FAIL: ${STATUS_JSON} yok — F2 scroll + Hub Akıcılık"
  echo "verdict: FAIL_NO_STATUS"
  echo "END_AGENT_FAZ4_REPORT"
  exit 0
fi

eval "$(node -e "
const fs=require('fs');
const min=Number(process.argv[2]);
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const live=Number(j.live_frame_sample_count||0);
const fused=Number(j.fused_hz_estimate||0);
const felt=j.felt_fluidity_estimate_percent;
const pct=j.field_completeness_percent;
const ok=live>=2 && fused>=min;
console.log('export FUSED='+fused);
console.log('export LIVE_SAMPLES='+live);
console.log('export FELT='+JSON.stringify(felt));
console.log('export PASTE_PCT='+JSON.stringify(pct));
console.log('export GATE_OK='+ok);
" "${STATUS_JSON}" "${INTEL_MIN}")"

echo "cpf3-status: live_samples=${LIVE_SAMPLES} fused_hz=${FUSED} felt=${FELT:-?} paste_pct=${PASTE_PCT:-?}"

if [[ "${GATE_OK}" != "true" ]]; then
  echo "FAIL: fused_hz < ${INTEL_MIN} veya yetersiz örnek (live_samples < 2)"
  echo "verdict: FAIL_FLUIDITY"
  echo "END_AGENT_FAZ4_REPORT"
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "$(dirname "${STATUS_JSON}")"
  printf '%s\n' "${CONTRACT}" > "${HOME}/Library/Application Support/lertivaint/${STAMP_NAME}"
  echo "OK: wrote ${HOME}/Library/Application Support/lertivaint/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "END_AGENT_FAZ4_REPORT"
exit 0