#!/usr/bin/env bash
# Intel Mac — Madde 1–5 ve Faz 2–9 sıradaki saha adımını önerir (stamp dosyalarına göre).
#
#   bash scripts/mac-explorer-intel-phase-next.sh
#   bash scripts/mac-explorer-intel-phase-next.sh --list
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-intel-phase-next-v1"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
LIST=0

for arg in "$@"; do
  case "${arg}" in
    --list) LIST=1 ;;
    -h | --help)
      sed -n '1,6p' "$0"
      exit 0
      ;;
  esac
done

echo "BEGIN_AGENT_INTEL_PHASE_NEXT"
echo "=== mac-explorer-intel-phase-next (${CONTRACT}) ==="
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"

node "${ROOT}/scripts/verify-mac-explorer-intel-phase-next.mjs"

has_stamp() {
  [[ -f "${SUPPORT}/$1" ]]
}

# id|stamp|next_command
read -r -d '' PHASE_ROWS <<'EOF' || true
madde1|mac-madde1-three-layer-100.ok|bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check --stamp
madde2|mac-madde2-tab-race-100.ok|bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check --stamp
madde3|mac-madde3-fluidity-truth-100.ok|bash scripts/mac-explorer-madde3-fluidity-truth-100-field.sh --check --stamp
madde4|mac-madde4-distribution-wave-100.ok|bash scripts/mac-explorer-madde4-distribution-wave-100-field.sh --check --stamp
madde5|mac-madde5-nav-meta-guard-100.ok|bash scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp
faz0|__baseline__|bash scripts/mac-explorer-field-baseline.sh
faz1|__repo_only__|node scripts/verify-faz1-shell-wave-pins.mjs
faz2|mac-faz2-tab-race-field.ok|bash scripts/mac-explorer-faz2-tab-race-field.sh --check --stamp
faz3|mac-faz3-ui-canvas-field.ok|bash scripts/mac-explorer-faz3-ui-canvas-field.sh --check --stamp
faz4|mac-faz4-cpf3-fluidity-field.ok|bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh --check --stamp
faz5|mac-faz5-parity-dual-field.ok|bash scripts/mac-explorer-faz5-parity-dual-field.sh --check --stamp
faz6|mac-faz6-cpf-parity-field.ok|bash scripts/mac-explorer-faz6-cpf-parity-field.sh --check --stamp
faz7|mac-faz7-daily-lock-field.ok|bash scripts/mac-explorer-faz7-daily-lock-field.sh --check --stamp
faz8|mac-faz8-intel-autopilot-field.ok|bash scripts/mac-explorer-faz8-intel-autopilot-field.sh --check --stamp
faz9|mac-faz9-intel-daily-ship-gate-field.ok|bash scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh --check --stamp
EOF

next_id=""
next_cmd=""
next_stamp=""

while IFS='|' read -r pid stamp cmd; do
  [[ -z "${pid}" ]] && continue
  done=0
  case "${stamp}" in
    __baseline__)
      if [[ "$(uname -s)" == "Darwin" ]]; then
        set +e
        bash "${ROOT}/scripts/mac-explorer-field-baseline.sh" >/dev/null 2>&1
        done=$?
        set -e
        [[ "${done}" -eq 0 ]] && done=1
      else
        done=-1
      fi
      status=$([[ "${done}" -eq 1 ]] && echo "OK" || echo "pending")
      ;;
    __repo_only__)
      set +e
      node "${ROOT}/scripts/verify-faz1-shell-wave-pins.mjs" >/dev/null 2>&1
      done=$?
      set -e
      [[ "${done}" -eq 0 ]] && done=1
      status=$([[ "${done}" -eq 1 ]] && echo "OK(repo)" || echo "pending")
      ;;
    *)
      if has_stamp "${stamp}"; then
        done=1
        status="OK"
      else
        done=0
        status="eksik"
      fi
      ;;
  esac

  if [[ "${LIST}" -eq 1 ]]; then
    echo "  ${pid}: ${status} (${stamp})"
  fi

  if [[ -z "${next_id}" && "${done}" -eq 0 ]]; then
    next_id="${pid}"
    next_cmd="${cmd}"
    next_stamp="${stamp}"
  fi
done <<<"${PHASE_ROWS}"

if [[ -n "${next_id}" ]]; then
  echo ""
  echo "sıradaki: ${next_id}"
  if [[ "${next_stamp}" != __* ]]; then
    echo "stamp: ${SUPPORT}/${next_stamp}"
  fi
  echo "komut: cd ~/lertivaint && git pull origin main && ${next_cmd}"
  if [[ "${next_id}" == "madde5" ]]; then
    echo "önce: bash scripts/mac-explorer-osr-input-diagnose.sh"
    echo "      LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash scripts/mac-explorer-faz2-tab-race-field.sh --check"
    echo "not: aktif≠committed ise doğru sekmeyi seç (P4 signoff)"
  fi
  if [[ "${next_id}" == "faz2" ]]; then
    echo "not: P4–P6 OSR signoff sonrası Faz 2 --stamp ile senkronize edin"
  fi
  echo "verdict: NEXT_${next_id}"
else
  echo ""
  echo "sıradaki: yok (Madde 1–5 + Faz 2–9 tamam veya Darwin dışı liste)"
  echo "günlük rutin:"
  echo "  bash scripts/mac-explorer-field-baseline.sh"
  echo "  bash scripts/mac-explorer-intel-daily-ship-gate.sh \"/Applications/Lertivaint Explorer.app\""
  echo "  bash scripts/mac-explorer-intel-paste-report.sh --refresh"
  echo "pre-ship (build sonrası): bash scripts/mac-explorer-pre-ship-program-closure.sh --mac-field \"/Applications/Lertivaint Explorer.app\""
  echo "verdict: COMPLETE_OR_NON_DARWIN"
fi

echo "END_AGENT_INTEL_PHASE_NEXT"