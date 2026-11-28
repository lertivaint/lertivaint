#!/usr/bin/env bash
# Faz 7 — günlük kilidi: baseline ALIGNED + Faz 2–6 stamps + CPF-8 terminal production_gate.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz7-daily-lock-v1"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
FAZ6_STAMP="${SUPPORT}/mac-faz6-cpf-parity-field.ok"
STAMP_NAME="mac-faz7-daily-lock-field.ok"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${DEFAULT_APP}"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz7-daily-lock-field.sh [--check] [--stamp]"
      echo "       mac-explorer-faz7-daily-lock-field.sh /path/Explorer.app [--check] [--stamp]"
      exit 0
      ;;
    *)
      if [[ "${arg}" == *".app"* ]]; then
        APP="${arg}"
      fi
      ;;
  esac
done

FIXTURE="${ROOT}/testdata/osr/mac-explorer-faz7-daily-lock-fixture.json"
CPF8_MIN="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).cpf8_terminal_min_percent)" "${FIXTURE}")"
REQUIRED_STAMPS="$(node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
console.log(j.required_stamps.join(' '));
" "${FIXTURE}")"
DAILY_SMOKE="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).daily_smoke_stamp)" "${FIXTURE}")"

echo "BEGIN_AGENT_FAZ7_REPORT"
echo "=== mac-explorer-faz7-daily-lock-field (${CONTRACT}) ==="
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"
node "${ROOT}/scripts/verify-mac-explorer-faz7-daily-lock.mjs"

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
  echo "verdict: PENDING_MANUAL"
  echo "END_AGENT_FAZ7_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ7_REPORT"
  exit 0
fi

if [[ ! -f "${FAZ6_STAMP}" ]]; then
  echo "FAIL: Faz 6 stamp yok — önce: bash scripts/mac-explorer-faz6-cpf-parity-field.sh --check --stamp"
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ7_REPORT"
  exit 0
fi

FAIL=0

baseline_out="$(bash "${ROOT}/scripts/mac-explorer-field-baseline.sh" "${APP}" 2>&1)" || true
baseline_verdict="$(printf '%s\n' "${baseline_out}" | grep '^verdict:' | tail -1 | sed 's/verdict: //' || true)"
echo "baseline: ${baseline_verdict:-?}"
if [[ "${baseline_verdict}" != "ALIGNED" ]]; then
  echo "FAIL: Faz 0 baseline ALIGNED gerekli"
  FAIL=1
fi

for stamp in ${REQUIRED_STAMPS}; do
  p="${SUPPORT}/${stamp}"
  if [[ -f "${p}" ]]; then
    echo "OK stamp ${stamp}"
  else
    echo "FAIL stamp yok: ${stamp}"
    FAIL=1
  fi
done

if [[ -f "${SUPPORT}/${DAILY_SMOKE}" ]]; then
  echo "OK ${DAILY_SMOKE}"
else
  echo "WARN: ${DAILY_SMOKE} yok (günlük smoke henüz koşmadı)"
fi

CPF8_STATUS="${SUPPORT}/cpf8-devtools-status-last.json"
if [[ ! -f "${CPF8_STATUS}" ]]; then
  echo "FAIL: cpf8 status yok — bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh"
  FAIL=1
else
  eval "$(node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
const pct=Number(j.field_completeness_percent??j.pct??0);
const tier=String(j.field_tier??j.tier??'');
const strict=Boolean(j.production_gate_strict_enabled??j.strict_production_gate);
const ok=pct>=Number(process.argv[2]) && tier.includes('production_gate');
console.log('export PCT='+pct);
console.log('export TIER='+JSON.stringify(tier));
console.log('export STRICT='+strict);
console.log('export OK='+ok);
" "${CPF8_STATUS}" "${CPF8_MIN}")"
  echo "cpf8-terminal: pct=${PCT} tier=${TIER} strict=${STRICT}"
  if [[ "${OK}" != "true" ]]; then
    echo "FAIL: Faz 7 cpf8 terminal pct≥${CPF8_MIN} production_gate gerekli"
    FAIL=1
  fi
fi

if [[ "${FAIL}" -ne 0 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ7_REPORT"
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "Günlük: bash scripts/mac-explorer-open-daily-driver.sh"
echo "END_AGENT_FAZ7_REPORT"
exit 0