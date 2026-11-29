#!/usr/bin/env bash
# CPF-1 motor Faz 0 — ship kilidi + baseline + tek URL bundled smoke (CPF-0 önkoşul).
#
#   bash scripts/mac-explorer-cpf1-motor-faz0-field.sh --check --stamp
#   LERTIVAINT_CPF1_FAZ0_GOLDEN=1 …  # isteğe bağlı golden 50 (uzun)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="cpf1-motor-faz0-v1"
APP="${LERTIVAINT_EXPLORER_APP:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_CPF1_FAZ0_STRICT:-0}"
GOLDEN="${LERTIVAINT_CPF1_FAZ0_GOLDEN:-0}"
STAMP_NAME="mac-cpf1-motor-faz0.ok"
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

echo "BEGIN_AGENT_CPF1_FAZ0_REPORT"
echo "=== mac-explorer-cpf1-motor-faz0-field (${CONTRACT}) ==="
echo "phase: 0 (CPF-0 ship kilidi · motor %100 yolunun başlangıcı)"
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"
echo "repo_git: $(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"
echo "app: ${APP}"

if [[ "${CHECK}" -eq 1 ]]; then
  LERTIVAINT_CPF1_FAZ0_FIELD_CHECK=1 node "${ROOT}/scripts/verify-cpf1-motor-faz0.mjs"
else
  node "${ROOT}/scripts/verify-cpf1-motor-faz0.mjs"
fi

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "--- Saha (Madde 4 dağıtım stamp) ---"
  echo "  1) cd ~/lertivaint && git pull origin main"
  echo "  2) bash scripts/mac-explorer-field-baseline.sh \"${APP}\"  → ALIGNED"
  echo "  3) bash scripts/mac-explorer-cpf1-motor-faz0-field.sh --check --stamp"
  echo "  4) Sonraki: Faz 1 golden (R-1) — tam golden için:"
  echo "     bash scripts/mac-explorer-golden-url-smoke.sh \"${APP}\""
  echo "verdict: PENDING_FIELD"
  echo "cpf1_motor_faz: 0"
  echo "cpf1_motor_next_faz: 1"
  echo "END_AGENT_CPF1_FAZ0_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "cpf1_motor_faz: 0"
  echo "END_AGENT_CPF1_FAZ0_REPORT"
  exit 0
fi

FAIL=0
fail() {
  echo "FAIL: $*"
  FAIL=1
}

if [[ ! -f "${SUPPORT}/mac-madde4-distribution-wave-100.ok" ]]; then
  fail "eksik mac-madde4-distribution-wave-100.ok (önce Madde 4)"
else
  echo "OK: prerequisite mac-madde4-distribution-wave-100.ok"
fi

if [[ ! -d "${APP}" ]]; then
  fail "Applications .app yok: ${APP}"
fi

baseline_out="$(bash "${ROOT}/scripts/mac-explorer-field-baseline.sh" "${APP}" 2>&1)" || true
baseline_verdict="$(printf '%s\n' "${baseline_out}" | grep '^verdict:' | tail -1 | sed 's/verdict: //' || true)"
echo "baseline: ${baseline_verdict:-?}"
if [[ "${baseline_verdict}" != "ALIGNED" ]]; then
  fail "baseline ALIGNED gerekli (şu an: ${baseline_verdict:-unknown})"
fi

echo "--- bundled smoke (example.com) ---"
if ! bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "https://example.com/"; then
  fail "bundled-renderer-smoke example.com"
else
  echo "OK: bundled smoke example.com"
fi

if [[ "${GOLDEN}" == "1" ]]; then
  echo "--- golden 50 URL (isteğe bağlı) ---"
  if ! bash "${ROOT}/scripts/mac-explorer-golden-url-smoke.sh" "${APP}"; then
    fail "golden-url-smoke"
  else
    echo "OK: golden-url-smoke"
  fi
fi

if [[ "${STRICT}" == "1" ]]; then
  qs_out="$(bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${APP}" 2>&1)" || true
  if printf '%s\n' "${qs_out}" | grep -qE 'SONUÇ:.*tamam|OK   wave'; then
    echo "OK: quick-strings wave pin"
  else
    fail "STRICT: quick-strings dalga işaretleri"
  fi
fi

if [[ "${FAIL}" -eq 1 ]]; then
  echo "verdict: FAIL"
  echo "cpf1_motor_completeness_percent: 0"
  echo "END_AGENT_CPF1_FAZ0_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 2; fi
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "cpf1_motor_faz: 0"
echo "cpf1_motor_faz0_percent: 100"
echo "cpf1_motor_next_faz: 1"
echo "cpf1_motor_next_script: mac-explorer-golden-url-smoke.sh (Faz 1 / CPF-1R-1)"
echo "END_AGENT_CPF1_FAZ0_REPORT"