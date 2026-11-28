#!/usr/bin/env bash
# Faz 6 — CPF-6…9 parity (günlük paste + CPF-8 signoff/terminal).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz6-cpf-parity-v1"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
FAZ5_STAMP="${SUPPORT}/mac-faz5-parity-dual-field.ok"
STAMP_NAME="mac-faz6-cpf-parity-field.ok"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz6-cpf-parity-field.sh [--check] [--stamp]"
      exit 0
      ;;
  esac
done

FIXTURE="${ROOT}/testdata/osr/mac-explorer-faz6-cpf-parity-fixture.json"
MIN6789="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).cpf6789_min_percent)" "${FIXTURE}")"
CPF8_SIGNOFF_MIN="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).cpf8_signoff_min_percent)" "${FIXTURE}")"
CPF8_TERM_MIN="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).cpf8_terminal_min_percent)" "${FIXTURE}")"

echo "BEGIN_AGENT_FAZ6_REPORT"
echo "=== mac-explorer-faz6-cpf-parity-field (${CONTRACT}) ==="
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
node "${ROOT}/scripts/verify-mac-explorer-faz6-cpf-parity.mjs"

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
  echo "END_AGENT_FAZ6_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ6_REPORT"
  exit 0
fi

if [[ ! -f "${FAZ5_STAMP}" ]]; then
  echo "WARN: Faz 5 stamp yok — önce Faz 5 --check --stamp"
fi

FAIL=0
check_pct_file() {
  local label="$1"
  local path="$2"
  local min="$3"
  if [[ ! -f "${path}" ]]; then
    echo "FAIL: ${label} yok (${path})"
    FAIL=1
    return
  fi
  eval "$(node -e "
const fs=require('fs');
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const pct=Number(j.field_completeness_percent??j.pct??0);
const tier=String(j.field_tier??j.tier??'');
const ok=pct>=Number(process.argv[2]);
console.log('export PCT='+pct);
console.log('export TIER='+JSON.stringify(tier));
console.log('export OK='+ok);
" "${path}" "${min}")"
  echo "${label}: pct=${PCT} tier=${TIER}"
  if [[ "${OK}" != "true" ]]; then
    FAIL=1
  fi
}

check_pct_file "cpf6" "${SUPPORT}/cpf6-web-compat-status-last.json" "${MIN6789}"
check_pct_file "cpf7" "${SUPPORT}/cpf7-extensions-status-last.json" "${MIN6789}"
check_pct_file "cpf9" "${SUPPORT}/cpf9-sync-status-last.json" "${MIN6789}"

CPF8_STATUS="${SUPPORT}/cpf8-devtools-status-last.json"
CPF8_SIGNOFF="${SUPPORT}/cpf8-devtools-field-100-signoff-last.json"
cpf8_ok=0
if [[ -f "${CPF8_SIGNOFF}" ]]; then
  eval "$(node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
const pct=Number(j.field_completeness_percent??0);
const ok=pct>=Number(process.argv[2]);
console.log('export SO_PCT='+pct);
console.log('export SO_OK='+ok);
" "${CPF8_SIGNOFF}" "${CPF8_SIGNOFF_MIN}")"
  echo "cpf8-signoff: pct=${SO_PCT} (min ${CPF8_SIGNOFF_MIN})"
  [[ "${SO_OK}" == "true" ]] && cpf8_ok=1
fi
if [[ -f "${CPF8_STATUS}" ]]; then
  eval "$(node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
const pct=Number(j.field_completeness_percent??j.pct??0);
const tier=String(j.field_tier??j.tier??'');
const ok=pct>=Number(process.argv[2]) && tier.includes('production_gate');
console.log('export ST_PCT='+pct);
console.log('export ST_TIER='+JSON.stringify(tier));
console.log('export ST_OK='+ok);
" "${CPF8_STATUS}" "${CPF8_TERM_MIN}")"
  echo "cpf8-status: pct=${ST_PCT} tier=${ST_TIER}"
  [[ "${ST_OK}" == "true" ]] && cpf8_ok=1
  if [[ "${ST_OK}" != "true" && "${SO_OK:-false}" == "true" ]]; then
    echo "not: günlük cpf8 export 85% — signoff 100% ile Faz 6 kapısı yeterli (G2 isteğe bağlı)."
  fi
fi
if [[ "${cpf8_ok}" -ne 1 ]]; then
  echo "FAIL: cpf8 — signoff≥${CPF8_SIGNOFF_MIN} veya terminal export pct=${CPF8_TERM_MIN} production_gate"
  FAIL=1
fi

if [[ "${FAIL}" -ne 0 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ6_REPORT"
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "END_AGENT_FAZ6_REPORT"
exit 0