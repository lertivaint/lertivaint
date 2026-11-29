#!/usr/bin/env bash
# Faz 9 — Intel günlük ship gate (repo verify + daily smoke + paste).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-faz9-intel-daily-ship-gate-v1"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
FAZ8_STAMP="${SUPPORT}/mac-faz8-intel-autopilot-field.ok"
STAMP_NAME="mac-faz9-intel-daily-ship-gate-field.ok"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${DEFAULT_APP}"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h|--help)
      echo "Usage: mac-explorer-faz9-intel-daily-ship-gate-field.sh [--check] [--stamp]"
      echo "       mac-explorer-faz9-intel-daily-ship-gate-field.sh /path/Explorer.app [--check] [--stamp]"
      exit 0
      ;;
    *)
      if [[ "${arg}" == *".app"* ]]; then
        APP="${arg}"
      fi
      ;;
  esac
done

FIXTURE="${ROOT}/testdata/osr/mac-explorer-faz9-intel-daily-ship-gate-fixture.json"
MIN_PCT="$(node -e "console.log(JSON.parse(require('fs').readFileSync(process.argv[1],'utf8')).signoff_json_min_percent)" "${FIXTURE}")"
REQUIRED_STAMPS="$(node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
console.log(j.required_stamps.join(' '));
" "${FIXTURE}")"

echo "BEGIN_AGENT_FAZ9_REPORT"
echo "=== mac-explorer-faz9-intel-daily-ship-gate-field (${CONTRACT}) ==="
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"
node "${ROOT}/scripts/verify-mac-explorer-faz9-intel-daily-ship-gate.mjs"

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
  echo "Not: ship gate golden smoke birkaç dakika sürebilir."
  echo "Sonra: bash scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh --check --stamp"
  echo "verdict: PENDING_MANUAL"
  echo "END_AGENT_FAZ9_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_FAZ9_REPORT"
  exit 0
fi

if [[ ! -f "${FAZ8_STAMP}" ]]; then
  echo "FAIL: Faz 8 stamp yok — önce: bash scripts/mac-explorer-faz8-intel-autopilot-field.sh --check --stamp"
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ9_REPORT"
  exit 0
fi

FAIL=0
for stamp in ${REQUIRED_STAMPS}; do
  path="${SUPPORT}/${stamp}"
  if [[ -f "${path}" ]]; then
    echo "stamp: OK ${stamp}"
  else
    echo "FAIL: stamp yok — ${path} (ship gate sonrası beklenir)"
    FAIL=1
  fi
done

for json_pair in \
  "cpf5-sandbox-field-100-signoff-last.json:production_sandbox" \
  "cpf8-devtools-field-100-signoff-last.json:production_gate"; do
  json_name="${json_pair%%:*}"
  tier_want="${json_pair##*:}"
  json_path="${SUPPORT}/${json_name}"
  if [[ ! -f "${json_path}" ]]; then
    echo "FAIL: ${json_name} yok — terminal field-100 script çalıştır"
    FAIL=1
    continue
  fi
  eval "$(node -e "
const fs=require('fs');
const min=Number(process.argv[2]);
const tierWant=process.argv[3];
const j=JSON.parse(fs.readFileSync(process.argv[1],'utf8'));
const pct=Number(j.field_completeness_percent ?? j.pct ?? 0);
const tier=j.field_tier ?? j.tier ?? '';
const ok=pct>=min;
console.log('export JSON_PCT='+pct);
console.log('export JSON_TIER='+JSON.stringify(tier));
console.log('export JSON_OK='+ok);
console.log('export TIER_MATCH='+(tier===tierWant));
" "${json_path}" "${MIN_PCT}" "${tier_want}")"
  echo "signoff: ${json_name} pct=${JSON_PCT} tier=${JSON_TIER}"
  [[ "${JSON_OK}" == "true" ]] || FAIL=1
  [[ "${TIER_MATCH}" == "true" ]] || echo "WARN: tier beklenen ${tier_want} değil (${JSON_TIER})"
done

NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
if [[ -f "${NAV_JSON}" ]]; then
  eval "$(node -e "
const j=JSON.parse(require('fs').readFileSync(process.argv[1],'utf8'));
console.log('export NAV_OK='+(j.ok===true));
" "${NAV_JSON}")"
  echo "nav: ok=${NAV_OK}"
  [[ "${NAV_OK}" == "true" ]] || FAIL=1
else
  echo "FAIL: ${NAV_JSON} yok"
  FAIL=1
fi

if [[ "${FAIL}" -ne 0 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_FAZ9_REPORT"
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "İsteğe bağlı: bash scripts/mac-explorer-osr-holistic-program-complete.sh --mac-field"
echo "END_AGENT_FAZ9_REPORT"
exit 0