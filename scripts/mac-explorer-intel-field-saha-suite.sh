#!/usr/bin/env bash
# Intel saha suite — tek terminal: repo zincirleri (+ isteğe bağlı tam / Mac smokes) + signoff kaydı.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${APP:-$DEFAULT_APP}"
MODE="fast"
CONTRACT="intel-field-saha-suite-v1"

for arg in "$@"; do
  case "${arg}" in
    --fast) MODE="fast" ;;
    --full) MODE="full" ;;
    --mac) MODE="mac" ;;
    --all) MODE="all" ;;
    *.app | */*.app)
      APP="${arg}"
      ;;
    -h | --help)
      echo "usage: $0 [--fast|--full|--mac] [/path/to/Lertivaint Explorer.app]"
      echo "  fast (default): operator matrix + Intel chain verify'ları"
      echo "  full: verify-shell-intel-field-program-signoff.mjs (uzun)"
      echo "  mac: Darwin + .app — CPF-3…12 Intel smokes + shell Intel smoke"
      echo "  all: --full then --mac (Darwin + .app)"
      exit 0
      ;;
  esac
done

if [[ "${1:-}" == *.app ]]; then
  APP="${1}"
fi

RECORD_DIR="${LERTIVAINT_RECORD_DIR:-${HOME}/Library/Application Support/lertivaint}"
RECORD_FILE="${RECORD_DIR}/intel-field-saha-suite-last.json"
STEPS_JSON="[]"
FAILED=0
PLATFORM="$(uname -s)"

record_step() {
  local id="$1"
  local ok="$2"
  local detail="${3:-}"
  STEPS_JSON="$(
    node -e "
      const steps = JSON.parse(process.argv[1]);
      steps.push({
        id: process.argv[2],
        ok: process.argv[3] === '1',
        at: new Date().toISOString(),
        detail: process.argv[4] || null,
      });
      console.log(JSON.stringify(steps));
    " "${STEPS_JSON}" "${id}" "${ok}" "${detail}"
  )"
}

run_node() {
  local id="$1"
  local script="$2"
  echo ""
  echo ">>> [${id}] node scripts/${script}"
  if node "${ROOT}/scripts/${script}"; then
    record_step "${id}" 1
  else
    record_step "${id}" 0 "exit nonzero"
    FAILED=1
  fi
}

echo "=== mac-explorer-intel-field-saha-suite ==="
echo "contract: ${CONTRACT}  mode: ${MODE}  platform: ${PLATFORM}  app: ${APP}"

run_node "intel-field-saha-suite" "verify-intel-field-saha-suite.mjs"

run_node "operator-matrix" "verify-shell-cursor-operator-matrix.mjs"
run_node "cpf3-field-100" "verify-cpf3-field-100-signoff.mjs"

FAST_CHAINS=(
  "verify-cpf5-sandbox-sf1-intel-field-chain.mjs"
  "verify-cpf6-intel-field-chain.mjs"
  "verify-cpf7-intel-field-chain.mjs"
  "verify-cpf8-intel-field-chain.mjs"
  "verify-cpf9-intel-field-chain.mjs"
  "verify-cpf10-intel-field-chain.mjs"
  "verify-cpf11-intel-field-chain.mjs"
  "verify-cpf12-intel-field-chain.mjs"
  "verify-cpf-intel-field-program-chain.mjs"
  "verify-shell-intel-field-program-chain.mjs"
)

for script in "${FAST_CHAINS[@]}"; do
  id="${script%.mjs}"
  id="${id#verify-}"
  run_node "${id}" "${script}"
done

if [[ "${MODE}" == "full" || "${MODE}" == "all" ]]; then
  run_node "cpf8-devtools-dt1-chain" "verify-cpf8-devtools-dt1-chain.mjs"
  run_node "shell-intel-field-program-signoff" "verify-shell-intel-field-program-signoff.mjs"
fi

MAC_MODE=false
if [[ "${MODE}" == "mac" ]]; then
  MAC_MODE=true
elif [[ "${MODE}" == "all" && "${PLATFORM}" == "Darwin" ]]; then
  MAC_MODE=true
elif [[ "${MODE}" == "full" && "${PLATFORM}" == "Darwin" && -d "${APP}" ]]; then
  MAC_MODE=true
fi

if [[ "${MODE}" == "all" && "${PLATFORM}" != "Darwin" ]]; then
  echo "skip: --all Mac smokeleri (Linux/CI — yalnızca --full repo kapısı çalıştırıldı)"
fi

if [[ "${MAC_MODE}" == "true" ]]; then
  if [[ "${PLATFORM}" != "Darwin" ]]; then
    record_step "mac-smokes" 0 "not Darwin"
    FAILED=1
  elif [[ ! -d "${APP}" ]]; then
    record_step "mac-smokes" 0 "missing app"
    FAILED=1
  else
    MAC_SMOKES=(
      "mac-explorer-cpf3-field-100-signoff.sh"
      "mac-explorer-cpf4-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf5-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf6-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf7-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf8-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf9-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf10-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf11-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf12-intel-field-signoff-smoke.sh"
      "mac-explorer-cpf-intel-field-program-signoff-smoke.sh"
      "mac-explorer-shell-intel-field-program-signoff-smoke.sh"
    )
    for smoke in "${MAC_SMOKES[@]}"; do
      echo ""
      echo ">>> [${smoke%.sh}] bash scripts/${smoke}"
      if bash "${ROOT}/scripts/${smoke}" "${APP}"; then
        record_step "${smoke%.sh}" 1
      else
        record_step "${smoke%.sh}" 0 "smoke failed"
        FAILED=1
      fi
    done
  fi
fi

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const record = {
    contract: process.argv[1],
    mode: process.argv[2],
    platform: process.argv[3],
    app_path: process.argv[4],
    signed_at: new Date().toISOString(),
    steps: JSON.parse(process.argv[5]),
    all_ok: process.argv[6] === '1',
  };
  fs.writeFileSync(process.argv[7], JSON.stringify(record, null, 2));
  console.log('wrote', process.argv[7]);
  console.log('marked', record.steps.length, 'steps; all_ok=', record.all_ok);
" \
  "${CONTRACT}" \
  "${MODE}" \
  "${PLATFORM}" \
  "${APP}" \
  "${STEPS_JSON}" \
  "$([[ ${FAILED} -eq 0 ]] && echo 1 || echo 0)" \
  "${RECORD_FILE}"

if [[ ${FAILED} -ne 0 ]]; then
  echo "HATA: saha suite — bir veya daha fazla adım başarısız (işaretli kayıt: ${RECORD_FILE})"
  exit 1
fi

echo "OK: ${CONTRACT} → ${RECORD_FILE}"