#!/usr/bin/env bash
# Faz 0 — tek gerçeklik çizgisi: repo dalgası ↔ kurulu ikili ↔ son nav diag.
#
#   bash scripts/mac-explorer-field-baseline.sh
#   bash scripts/mac-explorer-field-baseline.sh "/Applications/Lertivaint Explorer.app"
#
# Çıkış: 0 = hizalı (dalga + runtime-probe), 2 = apply-local-build / publish önerilir.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-field-baseline-v1"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${DEFAULT_APP}"
for arg in "$@"; do
  if [[ "${arg}" == *".app"* ]]; then
    APP="${arg}"
  fi
done
BIN="${APP}/Contents/MacOS/explorer-desktop"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
NAV="${SUPPORT}/explorer-osr-last-nav.json"
PERSIST="${SUPPORT}/profiles/default/shell-state.json"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "HATA: yalnızca macOS"
  exit 2
fi

GIT_SHA="$(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"
REPO_WAVE="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || true)"
CARGO_VER="$(grep '^version' "${ROOT}/apps/explorer-desktop/src-tauri/Cargo.toml" 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"

probe_rc=0
probe_summary=""
if [[ -x "${BIN}" ]]; then
  set +e
  probe_out="$(bash "${ROOT}/scripts/mac-explorer-runtime-probe.sh" "${APP}" 2>&1)"
  probe_rc=$?
  set -e
  probe_summary="$(printf '%s\n' "${probe_out}" | grep -E '^(SONUÇ:|  EKSIK|  OK  wave)' | head -n 8)"
else
  probe_summary="  (ikili yok)"
  probe_rc=3
fi

nav_wave=""
nav_ok=""
if [[ -f "${NAV}" ]] && command -v jq >/dev/null 2>&1; then
  nav_wave="$(jq -r '.shell_fix_wave // empty' "${NAV}" 2>/dev/null || true)"
  nav_ok="$(jq -r '.ok // empty' "${NAV}" 2>/dev/null || true)"
fi

bundle_ver="?"
if [[ -f "${APP}/Contents/Info.plist" ]]; then
  bundle_ver="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${APP}/Contents/Info.plist" 2>/dev/null || echo '?')"
fi

index_query=""
INDEX="${APP}/Contents/Resources/_up_/ui/index.html"
[[ -f "${INDEX}" ]] || INDEX="${APP}/Contents/Resources/ui/index.html"
if [[ -f "${INDEX}" ]]; then
  index_query="$(grep -Eo 'main\.js\?v=[^"]+' "${INDEX}" 2>/dev/null | head -1 | sed 's/main.js?v=//' || true)"
fi

gaps=()
[[ -n "${REPO_WAVE}" ]] || gaps+=("repo wave okunamadı")
[[ -d "${APP}" ]] || gaps+=("Applications .app yok")
[[ -x "${BIN}" ]] || gaps+=("explorer-desktop ikilisi yok")
[[ "${bundle_ver}" == "${CARGO_VER}" ]] || gaps+=("bundle ${bundle_ver} ≠ kaynak Cargo ${CARGO_VER}")
[[ "${probe_rc}" -eq 0 ]] || gaps+=("runtime-probe rc=${probe_rc}")
if [[ -n "${REPO_WAVE}" && -n "${nav_wave}" && "${nav_wave}" != "${REPO_WAVE}" ]]; then
  gaps+=("nav shell_fix_wave (${nav_wave}) ≠ repo (${REPO_WAVE})")
fi
if [[ -n "${REPO_WAVE}" && -n "${index_query}" && "${index_query}" != "${REPO_WAVE}" ]]; then
  gaps+=("bundle index main.js?v (${index_query}) ≠ repo (${REPO_WAVE})")
fi

verdict="ALIGNED"
if [[ "${#gaps[@]}" -gt 0 ]]; then
  if [[ "${probe_rc}" -ne 0 ]] || [[ "${bundle_ver}" != "${CARGO_VER}" ]]; then
    verdict="NEED_APPLY_LOCAL_BUILD"
  else
    verdict="NEED_REVIEW"
  fi
fi

stamp_line() {
  local p="$1"
  local label="$2"
  if [[ -f "${p}" ]]; then
    local meta
    meta="$(stat -f "%Sm %z bytes %N" -t "%Y-%m-%d %H:%M:%S" "${p}")"
    echo "  OK ${meta} (${label})"
  else
    echo "  -- ${label}: yok"
  fi
}

prod_sandbox="?"
if [[ -f "${PERSIST}" ]] && command -v jq >/dev/null 2>&1; then
  prod_sandbox="$(jq -r '.shell_settings.production_sandbox_enabled // "?"' "${PERSIST}" 2>/dev/null || echo '?')"
fi

echo "BEGIN_AGENT_BASELINE_REPORT"
echo "=== mac-explorer-field-baseline (${CONTRACT}) ==="
echo "generated_utc: $(date -u +%Y-%m-%dT%H:%MZ)"
echo "repo: ${ROOT}"
echo "git: ${GIT_SHA}"
echo "app: ${APP}"
echo "cargo_version: ${CARGO_VER}"
echo "bundle_version: ${bundle_ver}"
echo ""
echo "--- Dalga hizası ---"
echo "repo_wave: ${REPO_WAVE:-?}"
echo "bundle_index_query: ${index_query:-?}"
echo "last_nav_wave: ${nav_wave:-?}"
echo "last_nav_ok: ${nav_ok:-?}"
echo "verdict: ${verdict}"
if [[ "${#gaps[@]}" -gt 0 ]]; then
  echo "--- Gap ---"
  i=1
  for g in "${gaps[@]}"; do
    echo "  ${i}. ${g}"
    i=$((i + 1))
  done
fi
echo ""
echo "--- runtime-probe özeti ---"
echo "${probe_summary}"
echo ""
echo "--- Stamps (özet) ---"
stamp_line "${SUPPORT}/mac-osr-tab-sync-signoff.ok" "tab-sync"
stamp_line "${SUPPORT}/mac-osr-three-layer-program-signoff.ok" "three-layer"
stamp_line "${SUPPORT}/shell-daily-smoke.ok" "daily-smoke"
stamp_line "${SUPPORT}/mac-faz4-cpf3-fluidity-field.ok" "faz4-fluidity"
echo "persist production_sandbox_enabled: ${prod_sandbox}"
echo ""
echo "--- Sonraki (verdict'e göre) ---"
case "${verdict}" in
  ALIGNED)
    if [[ -f "${SUPPORT}/mac-faz4-cpf3-fluidity-field.ok" ]]; then
      echo "  Faz 4 CPF-3 Hz: TAMAM (mac-faz4-cpf3-fluidity-field.ok)"
    fi
    if [[ -f "${SUPPORT}/mac-faz9-intel-daily-ship-gate-field.ok" ]]; then
      echo "  Intel Faz 0→9: TAMAM — günlük: open-daily-driver + baseline + paste --refresh"
    elif [[ -f "${SUPPORT}/mac-faz8-intel-autopilot-field.ok" ]]; then
      echo "  Devam: Faz 9 ship gate: bash scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh"
    elif [[ -f "${SUPPORT}/mac-faz7-daily-lock-field.ok" ]]; then
      echo "  Devam: Faz 8 autopilot: bash scripts/mac-explorer-faz8-intel-autopilot-field.sh"
    elif [[ -f "${SUPPORT}/mac-faz6-cpf-parity-field.ok" ]]; then
      echo "  Devam: Faz 7 daily lock: bash scripts/mac-explorer-faz7-daily-lock-field.sh --check --stamp"
    elif [[ -f "${SUPPORT}/mac-faz5-parity-dual-field.ok" ]]; then
      echo "  Devam: Faz 6 CPF parity: bash scripts/mac-explorer-faz6-cpf-parity-field.sh"
    elif [[ -f "${SUPPORT}/mac-faz4-cpf3-fluidity-field.ok" ]]; then
      echo "  Devam: Faz 5 parity: bash scripts/mac-explorer-faz5-parity-dual-field.sh"
    elif [[ -f "${SUPPORT}/mac-faz3-ui-canvas-field.ok" ]]; then
      echo "  Devam: Faz 4 fluidity: bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh"
    else
      echo "  Devam: Faz 3 canvas: bash scripts/mac-explorer-faz3-ui-canvas-field.sh"
    fi
    echo "  Günlük: bash scripts/mac-explorer-open-daily-driver.sh"
    ;;
  NEED_APPLY_LOCAL_BUILD)
    echo "  1) cd ~/lertivaint && git pull origin main"
    echo "  2) bash scripts/mac-explorer-apply-local-build.sh"
    echo "  3) Tekrar: bash scripts/mac-explorer-field-baseline.sh"
    ;;
  *)
    echo "  bash scripts/mac-explorer-intel-paste-report.sh --refresh"
    echo "  bash scripts/mac-explorer-apply-local-build.sh  # dalga/ikili şüpheliyse"
    ;;
esac
echo "END_AGENT_BASELINE_REPORT"

if [[ "${verdict}" == "ALIGNED" ]]; then
  exit 0
fi
exit 2