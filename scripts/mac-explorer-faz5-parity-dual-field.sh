#!/usr/bin/env bash
# Faz 5 — parity dual view (günlük paste §4 vs terminal/signoff CPF-5).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz5-parity-dual-v1"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
STATUS_JSON="${SUPPORT}/cpf5-sandbox-status-last.json"
SIGNOFF_JSON="${SUPPORT}/cpf5-sandbox-field-100-signoff-last.json"
FAZ4_STAMP="${SUPPORT}/mac-faz4-cpf3-fluidity-field.ok"
STAMP_NAME="mac-faz5-parity-dual-field.ok"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz5-parity-dual-field.sh [--check] [--stamp]"
      exit 0
      ;;
  esac
done

FIXTURE="${ROOT}/testdata/osr/mac-explorer-faz5-parity-dual-fixture.json"
TERMINAL_MIN="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).cpf5_terminal_min_percent)" "${FIXTURE}")"
SIGNOFF_MIN="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).cpf5_signoff_min_percent)" "${FIXTURE}")"

echo "BEGIN_AGENT_FAZ5_REPORT"
echo "=== mac-explorer-faz5-parity-dual-field (${CONTRACT}) ==="
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
node "${ROOT}/scripts/verify-mac-explorer-faz5-parity-dual.mjs"

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
for (const s of j.scenarios) {
  console.log('  '+s.id+': '+s.title);
  console.log('      '+s.steps);
}
" "${FIXTURE}"
  echo ""
  echo "Dual view: production_sandbox_enabled=False iken paste §4 düşük pct; terminal export 100 tek gerçeklik."
  echo "verdict: PENDING_MANUAL"
  echo "END_AGENT_FAZ5_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ5_REPORT"
  exit 0
fi

if [[ ! -f "${FAZ4_STAMP}" ]]; then
  echo "WARN: Faz 4 stamp yok (${FAZ4_STAMP}) — önce Faz 4 --check --stamp"
fi

FAIL=0
if [[ ! -f "${STATUS_JSON}" ]]; then
  echo "FAIL: ${STATUS_JSON} yok — P2 terminal export"
  FAIL=1
else
  eval "$(node -e "
const fs=require('fs');
const min=Number(process.argv[2]);
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const pct=Number(j.field_completeness_percent??j.pct??0);
const tier=String(j.field_tier??j.tier??'');
const enforce=!!j.sandbox_enforce_effective;
const seatbelt=!!j.macos_seatbelt_effective;
const ok=pct>=min && tier.includes('production_sandbox');
console.log('export CPF5_PCT='+pct);
console.log('export CPF5_TIER='+JSON.stringify(tier));
console.log('export CPF5_ENFORCE='+enforce);
console.log('export CPF5_SEATBELT='+seatbelt);
console.log('export CPF5_STATUS_OK='+ok);
" "${STATUS_JSON}" "${TERMINAL_MIN}")"
  echo "cpf5-status: pct=${CPF5_PCT} tier=${CPF5_TIER} enforce=${CPF5_ENFORCE} seatbelt=${CPF5_SEATBELT}"
  if [[ "${CPF5_STATUS_OK}" != "true" ]]; then
    echo "FAIL: terminal export pct < ${TERMINAL_MIN} veya tier production_sandbox değil"
    FAIL=1
  fi
fi

if [[ ! -f "${SIGNOFF_JSON}" ]]; then
  echo "FAIL: ${SIGNOFF_JSON} yok — terminal script signoff zincirini çalıştırmalı"
  FAIL=1
else
  eval "$(node -e "
const fs=require('fs');
const min=Number(process.argv[2]);
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const pct=Number(j.field_completeness_percent??0);
const ok=pct>=min;
console.log('export SIGNOFF_PCT='+pct);
console.log('export SIGNOFF_OK='+ok);
" "${SIGNOFF_JSON}" "${SIGNOFF_MIN}")"
  echo "cpf5-signoff-record: pct=${SIGNOFF_PCT} (min ${SIGNOFF_MIN})"
  if [[ "${SIGNOFF_OK}" != "true" ]]; then
    FAIL=1
  fi
fi

if [[ -f "${SUPPORT}/lertivaint-explorer-persist.json" ]]; then
  PROD="$(python3 -c "import json; print(json.load(open('${SUPPORT}/lertivaint-explorer-persist.json')).get('production_sandbox_enabled'))" 2>/dev/null || echo "?")"
  echo "persist production_sandbox_enabled: ${PROD}"
  echo "not: persist False ise paste --refresh §4 pct=50 beklenir (dual view)."
fi

if [[ "${FAIL}" -ne 0 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ5_REPORT"
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "END_AGENT_FAZ5_REPORT"
exit 0