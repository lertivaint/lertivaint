#!/usr/bin/env bash
# Madde 4 — dağıtım döngüsü %100 (baseline ALIGNED + dalga hizası + apply yolu).
#
#   bash scripts/mac-explorer-madde4-distribution-wave-100-field.sh --check --stamp
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-madde4-distribution-wave-100-v1"
APP="${LERTIVAINT_EXPLORER_APP:-/Applications/Lertivaint Explorer.app}"
STRICT="${LERTIVAINT_MADDE4_STRICT:-0}"
STAMP_NAME="mac-madde4-distribution-wave-100.ok"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
CHECK=0
STAMP=0

for arg in "$@"; do
  case "${arg}" in
    --check) CHECK=1 ;;
    --stamp) STAMP=1 ;;
    -h | --help)
      sed -n '1,5p' "$0"
      exit 0
      ;;
    *.app) APP="${arg}" ;;
  esac
done

echo "BEGIN_AGENT_MADDE4_REPORT"
echo "=== mac-explorer-madde4-distribution-wave-100-field (${CONTRACT}) ==="
echo "madde: 4 (dağıtım döngüsü)"
echo "repo_wave: $(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"
echo "repo_git: $(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"
echo "app: ${APP}"

if [[ "${CHECK}" -eq 1 ]]; then
  LERTIVAINT_MADDE4_FIELD_CHECK=1 node "${ROOT}/scripts/verify-mac-explorer-madde4-distribution-wave-100.mjs"
else
  node "${ROOT}/scripts/verify-mac-explorer-madde4-distribution-wave-100.mjs"
fi

if [[ "${CHECK}" -eq 0 ]]; then
  echo ""
  echo "--- Saha (Madde 3 tamam) ---"
  echo "  1) cd ~/lertivaint && git pull origin main"
  echo "  2) bash scripts/mac-explorer-field-baseline.sh  → ALIGNED"
  echo "  3) NEED_APPLY ise: bash scripts/mac-explorer-apply-local-build.sh && baseline tekrar"
  echo "  4) bash scripts/mac-explorer-quick-strings.sh \"${APP}\""
  echo "  5) bash scripts/mac-explorer-madde4-distribution-wave-100-field.sh --check --stamp"
  echo "verdict: PENDING_FIELD"
  echo "END_AGENT_MADDE4_REPORT"
  exit 0
fi

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "verdict: SKIP_NON_DARWIN"
  echo "END_AGENT_MADDE4_REPORT"
  exit 0
fi

FAIL=0
fail() {
  echo "FAIL: $*"
  FAIL=1
}

if [[ ! -f "${SUPPORT}/mac-madde3-fluidity-truth-100.ok" ]]; then
  fail "eksik mac-madde3-fluidity-truth-100.ok"
else
  echo "OK: prerequisite mac-madde3-fluidity-truth-100.ok"
fi

baseline_out="$(bash "${ROOT}/scripts/mac-explorer-field-baseline.sh" "${APP}" 2>&1)" || true
baseline_verdict="$(printf '%s\n' "${baseline_out}" | grep '^verdict:' | tail -1 | sed 's/verdict: //' || true)"
echo "baseline: ${baseline_verdict:-?}"
if [[ "${baseline_verdict}" != "ALIGNED" ]]; then
  fail "Faz 0 baseline ALIGNED gerekli (şu an: ${baseline_verdict:-unknown}) — apply-local-build"
fi

qs_out="$(bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${APP}" 2>&1)" || true
if printf '%s\n' "${qs_out}" | grep -q 'SONUÇ:.*tamam'; then
  echo "OK: quick-strings UI dalga işaretleri"
elif printf '%s\n' "${qs_out}" | grep -q '  OK   wave'; then
  echo "OK: quick-strings wave pin"
else
  fail "quick-strings dalga/UI işaretleri eksik"
fi

WAVE_REPO="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"
if [[ -f "${SUPPORT}/explorer-osr-last-nav.json" ]]; then
  NAV_WAVE="$(node -e "console.log(require(process.argv[1]).shell_fix_wave||'');" "${SUPPORT}/explorer-osr-last-nav.json")"
  if [[ -n "${WAVE_REPO}" && "${NAV_WAVE}" != "${WAVE_REPO}" ]]; then
    fail "nav wave ${NAV_WAVE} ≠ repo ${WAVE_REPO}"
  else
    echo "OK: nav wave aligned (${NAV_WAVE})"
  fi
fi

if [[ "${STRICT}" == "1" ]]; then
  if [[ ! -x "${APP}/Contents/MacOS/explorer-desktop" ]]; then
    fail "STRICT: explorer-desktop yok"
  fi
  CARGO_VER="$(grep '^version' "${ROOT}/apps/explorer-desktop/src-tauri/Cargo.toml" | head -1 | sed 's/.*"\(.*\)".*/\1/')"
  BUNDLE_VER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${APP}/Contents/Info.plist" 2>/dev/null || echo '?')"
  if [[ "${BUNDLE_VER}" != "${CARGO_VER}" ]]; then
    fail "STRICT: bundle ${BUNDLE_VER} ≠ cargo ${CARGO_VER}"
  else
    echo "OK: bundle version ${BUNDLE_VER}"
  fi
fi

if [[ "${FAIL}" -eq 1 ]]; then
  echo "verdict: FAIL"
  echo "END_AGENT_MADDE4_REPORT"
  if [[ "${STRICT}" == "1" ]]; then exit 2; fi
  exit 0
fi

if [[ "${STAMP}" -eq 1 ]]; then
  mkdir -p "${SUPPORT}"
  printf '%s\n' "${CONTRACT}" > "${SUPPORT}/${STAMP_NAME}"
  echo "OK: wrote ${SUPPORT}/${STAMP_NAME}"
fi

echo "verdict: PASS"
echo "madde4_completeness_percent: 100"
echo "END_AGENT_MADDE4_REPORT"
exit 0