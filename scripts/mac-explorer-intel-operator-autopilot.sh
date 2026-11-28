#!/usr/bin/env bash
# Intel / gömülü dmg — tek terminal, GUI’siz operatör turu (omnibox / Hub / Ayarlar yok).
# Motor smoke + otomatik GUI navigate (LERTIVAINT_EXPLORER_OSR_GUI_SMOKE) + nav JSON + parity export.
#
#   bash scripts/mac-explorer-intel-operator-autopilot.sh
#   bash scripts/mac-explorer-intel-operator-autopilot.sh --faz-c
#   bash scripts/mac-explorer-intel-operator-autopilot.sh --with-runbook
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${APP:-/Applications/Lertivaint Explorer.app}"
BIN="${APP}/Contents/MacOS/explorer-desktop"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
NAV="${SUPPORT}/explorer-osr-last-nav.json"
PERSIST="${SUPPORT}/profiles/default/shell-state.json"
GUI_RESULT="${SUPPORT}/explorer-osr-smoke-result.json"
SANDBOX_JSON="${SUPPORT}/cpf5-sandbox-status-last.json"

DO_FAZ_C=0
WITH_RUNBOOK=0
gaps=()

usage() {
  cat <<'EOF'
usage: mac-explorer-intel-operator-autopilot.sh [options]

  Tam otomatik (terminal):
    1) Explorer kapat
    2) bundled renderer smoke
    3) persist: üretim sandbox KAPALI
    4) GUI OSR smoke → example.com (env yok — Dock’a yakın)
    5) explorer-osr-last-nav + triyaj özeti
    6) explorer-desktop --export-operator-parity-json

options:
  --faz-c       Adım 3 sonrası üretim sandbox AÇ → GUI smoke tekrar → export (Faz C dene)
  --with-runbook  Sonda mac-explorer-intel-black-screen-runbook.sh (salt okuma)
  -h|--help
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --faz-c) DO_FAZ_C=1; shift ;;
    --with-runbook) WITH_RUNBOOK=1; shift ;;
    -h | --help)
      usage
      exit 0
      ;;
    *.app)
      APP="$1"
      BIN="${APP}/Contents/MacOS/explorer-desktop"
      shift
      ;;
    *)
      echo "bilinmeyen: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: yalnızca macOS"
  exit 0
fi

if [[ ! -x "${BIN}" ]]; then
  echo "HATA: ${BIN} yok"
  exit 3
fi

section() {
  echo ""
  echo "════════════════════════════════════════════════════════════"
  echo "  $*"
  echo "════════════════════════════════════════════════════════════"
}

quit_explorer() {
  osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
  pkill -x explorer-desktop 2>/dev/null || true
  sleep 2
}

patch_production_sandbox_pref() {
  local want="$1"
  python3 - <<'PY' "${PERSIST}" "${want}"
import json, os, sys
path, want = sys.argv[1], sys.argv[2] == "1"
os.makedirs(os.path.dirname(path), exist_ok=True)
data = {}
if os.path.isfile(path):
    with open(path, encoding="utf-8") as f:
        data = json.load(f)
settings = data.setdefault("shell_settings", {})
settings["production_sandbox_enabled"] = want
with open(path, "w", encoding="utf-8") as f:
    json.dump(data, f, indent=2)
    f.write("\n")
print(f"persist: production_sandbox_enabled={want} → {path}")
PY
}

nav_classify() {
  python3 - <<'PY' "${NAV}"
import json, os, sys
p = sys.argv[1]
if not os.path.isfile(p):
    print("MISSING")
    raise SystemExit(3)
d = json.load(open(p))
ok = bool(d.get("ok"))
fw = int(d.get("frame_width") or 0)
err = d.get("err") or ""
blank = d.get("shm_blank_ratio")
if ok and fw > 0:
    if blank is not None and float(blank) >= 0.92:
        print("YELLOW blank_shm")
    else:
        print("GREEN motor_ok")
elif not ok and ("navigation_committed" in err or fw == 0):
    print("RED A_renderer_death")
else:
    print("YELLOW indeterminate")
PY
}

print_gap_from_nav() {
  local verdict="$1"
  case "${verdict}" in
    GREEN*) ;;
    RED*) gaps+=("nav RED (A) — persist sandbox kapalı + yeni publish; geçici: daily-driver") ;;
    YELLOW*) gaps+=("nav sarı — CEF reset veya GUI smoke tekrar") ;;
    MISSING*) gaps+=("nav kaydı yok — GUI smoke başarısız olabilir") ;;
  esac
}

run_gui_osr_smoke() {
  local label="$1"
  section "GUI otomatik navigate (${label})"
  quit_explorer
  rm -f "${GUI_RESULT}"
  set +e
  bash "${ROOT}/scripts/mac-explorer-app-gui-osr-smoke.sh" "${APP}"
  local rc=$?
  set -e
  echo "  gui_osr_smoke_rc=${rc}"
  if [[ "${rc}" -ne 0 ]]; then
    gaps+=("GUI OSR smoke FAIL (${label}) rc=${rc}")
  fi
  if [[ -f "${GUI_RESULT}" ]]; then
    python3 -m json.tool "${GUI_RESULT}" 2>/dev/null | head -20 || cat "${GUI_RESULT}"
  else
    echo "  (explorer-osr-smoke-result.json yok)"
  fi
  echo ""
  if [[ -f "${NAV}" ]]; then
    python3 -m json.tool "${NAV}" 2>/dev/null | head -25 || cat "${NAV}"
    set +e
    local v
    v="$(nav_classify)"
    echo ""
    echo "  nav_verdict: ${v}"
    print_gap_from_nav "${v}"
    set -e
  else
    gaps+=("explorer-osr-last-nav.json yazılmadı")
  fi
  return "${rc}"
}

export_parity_json() {
  local cpf5_field="${1:-0}"
  section "Parity JSON (terminal, GUI yok)"
  quit_explorer
  set +e
  if [[ "${cpf5_field}" == "1" ]]; then
    LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT=1 \
      bash "${ROOT}/scripts/mac-explorer-export-operator-parity-json.sh" "${APP}"
  else
    bash "${ROOT}/scripts/mac-explorer-export-operator-parity-json.sh" "${APP}"
  fi
  local rc=$?
  set -e
  if [[ -f "${SANDBOX_JSON}" ]]; then
    python3 - <<'PY' "${SANDBOX_JSON}"
import json, sys
j = json.load(open(sys.argv[1]))
print("  sandbox field:", j.get("field_completeness_percent"), "%", j.get("field_tier"))
print("  enforce_effective:", j.get("sandbox_enforce_effective"))
print("  site_per_process:", j.get("site_per_process_enforced"))
PY
  fi
  return "${rc}"
}

echo "=== mac-explorer-intel-operator-autopilot ==="
echo "app: ${APP}"
echo "repo: $(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"

section "0) Kapat"
quit_explorer
echo "  Explorer kapalı"

section "1) Motor smoke (bundled CEF)"
set +e
LERTIVAINT_SANDBOX_ENFORCE=0 \
  bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "https://example.com/" 2>&1 | tail -n 6
smoke_rc=$?
set -e
echo "  bundled_smoke_rc=${smoke_rc}"
[[ "${smoke_rc}" -eq 0 ]] || gaps+=("bundled smoke FAIL")

section "2) Persist — üretim sandbox KAPALI (Dock denemesi)"
patch_production_sandbox_pref 0

run_gui_osr_smoke "dock_benzeri (env yok, sandbox pref kapalı)" || true

section "3) Parity export (kapalı sandbox sonrası)"
export_parity_json || true

if [[ "${DO_FAZ_C}" -eq 1 ]]; then
  section "4) Faz C — üretim sandbox AÇ"
  patch_production_sandbox_pref 1
  run_gui_osr_smoke "faz_c_production_sandbox_açık" || true
  # Gömülü dmg: persist tek başına headless export rubriğini yükseltmez; SF-6 terminal ölçümü ile aynı env.
  export_parity_json 1 || true
  if [[ -f "${SANDBOX_JSON}" ]]; then
    pct="$(python3 -c "import json; print(json.load(open('${SANDBOX_JSON}')).get('field_completeness_percent',0))")"
    if [[ "${pct}" -lt 70 ]]; then
      gaps+=("Faz C: sandbox field export %${pct} < 70 — LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT=1 sonrası beklenen ≥70")
    fi
  fi
  echo ""
  echo "  Faz C bitti — günlük kullanım için: patch_production_sandbox_pref 0 + tekrar GUI smoke"
  patch_production_sandbox_pref 0
fi

section "5) Triage özeti (script)"
if [[ -x "${ROOT}/scripts/mac-explorer-black-screen-triage.sh" ]]; then
  quit_explorer
  bash "${ROOT}/scripts/mac-explorer-black-screen-triage.sh" "${APP}" 2>&1 | tail -n 15
fi

section "EKSİKLER / SONRAKİ KOD"
if [[ "${#gaps[@]}" -eq 0 ]]; then
  echo "  Otomatik gap yok — Dock benzeri GUI smoke + nav yeşil hedefi."
  echo "  İsteğe bağlı: bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""
else
  i=1
  for g in "${gaps[@]}"; do
    echo "  ${i}. ${g}"
    i=$((i + 1))
  done
fi

if [[ "${WITH_RUNBOOK}" -eq 1 ]]; then
  section "Runbook (salt okuma)"
  bash "${ROOT}/scripts/mac-explorer-intel-black-screen-runbook.sh" || true
fi

echo ""
echo "Tekrar: bash scripts/mac-explorer-intel-operator-autopilot.sh --faz-c"