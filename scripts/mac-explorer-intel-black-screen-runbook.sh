#!/usr/bin/env bash
# Intel / gömülü dmg siyah viewport — Faz 0→4 tek terminal runbook (okuma + isteğe bağlı launch/smoke/pull).
# Kullanım:
#   bash scripts/mac-explorer-intel-black-screen-runbook.sh
#   bash scripts/mac-explorer-intel-black-screen-runbook.sh --launch
#   bash scripts/mac-explorer-intel-black-screen-runbook.sh --pull --smoke
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${APP:-/Applications/Lertivaint Explorer.app}"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
NAV="${SUPPORT}/explorer-osr-last-nav.json"
SANDBOX="${SUPPORT}/cpf5-sandbox-status-last.json"

DO_LAUNCH=0
DO_PULL=0
DO_SMOKE=0
DO_DOCK_PROBE=0
DO_AUTOPILOT=0

usage() {
  cat <<'EOF'
usage: mac-explorer-intel-black-screen-runbook.sh [options] [/path/to.app]

  Tek çıktıda: repo ↔ .app uyumu, triyaj, günlük sürücü, smoke, Faz 3 build komutları,
  Faz C sandbox kontrol listesi, eksikler özeti.

options:
  --launch      Explorer ⌘Q → daily-driver ile aç (sonra omnibox navigate gerekir)
  --pull        git pull origin main (repo kökünde)
  --smoke       Explorer kapalıyken bundled renderer smoke
  --dock-probe  --launch sonrası ⌘Q + env'siz open -a (yalnızca yeni binary testi için)
  --autopilot   GUI/Hub/Ayarlar olmadan tam tur: mac-explorer-intel-operator-autopilot.sh
  -h|--help

Not: git pull kaynağı günceller; /Applications .app ancak publish/build ile değişir.
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --launch) DO_LAUNCH=1; shift ;;
    --pull) DO_PULL=1; shift ;;
    --smoke) DO_SMOKE=1; shift ;;
    --dock-probe) DO_DOCK_PROBE=1; shift ;;
    --autopilot) DO_AUTOPILOT=1; shift ;;
    -h | --help)
      usage
      exit 0
      ;;
    *.app)
      APP="$1"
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

CARGO_VER="$(grep '^version' "${ROOT}/apps/explorer-desktop/src-tauri/Cargo.toml" 2>/dev/null | head -1 | sed 's/.*"\(.*\)".*/\1/' || echo '?')"
WAVE_SRC="$(grep 'EXPLORER_SHELL_FIX_WAVE:' "${ROOT}/apps/explorer-desktop/src-tauri/src/lib.rs" 2>/dev/null | sed -n 's/.*= "\([^"]*\)".*/\1/p' | head -1 || echo '?')"
MAIN_HEAD="$(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"

gaps=()

section() {
  echo ""
  echo "════════════════════════════════════════════════════════════"
  echo "  $*"
  echo "════════════════════════════════════════════════════════════"
}

nav_verdict() {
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

if [[ "${DO_AUTOPILOT}" -eq 1 ]]; then
  exec env APP="${APP}" bash "${ROOT}/scripts/mac-explorer-intel-operator-autopilot.sh"
fi

echo "=== mac-explorer-intel-black-screen-runbook ==="
echo "repo: ${ROOT}"
echo "app:  ${APP}"
echo "git:  ${MAIN_HEAD}  cargo=${CARGO_VER}  wave_src=${WAVE_SRC}"
echo ""

section "ÖN — script ve repo"
for s in \
  mac-explorer-open-daily-driver.sh \
  mac-explorer-black-screen-triage.sh \
  mac-explorer-read-osr-nav-diag.sh \
  mac-explorer-bundled-renderer-smoke.sh \
  mac-explorer-apply-local-build.sh \
  mac-vitrin-publish-cef-auto.sh; do
  if [[ -x "${ROOT}/scripts/${s}" ]]; then
    echo "  OK  scripts/${s}"
  else
    echo "  EKSIK  scripts/${s}"
    gaps+=("repo: scripts/${s} yok (git pull — PR #1277 triyaj+daily-driver)")
  fi
done

if [[ "${DO_PULL}" -eq 1 ]]; then
  echo ""
  echo "--- git pull origin main ---"
  git -C "${ROOT}" pull origin main || gaps+=("git pull başarısız")
fi

section "FAZ 0 — günlük sürücü + nav yeşil"
if [[ ! -d "${APP}" ]]; then
  echo "  EKSIK: ${APP}"
  gaps+=("Faz0: Explorer kurulu değil")
else
  AVER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${APP}/Contents/Info.plist" 2>/dev/null || echo '?')"
  echo "  Applications sürüm: ${AVER}  (kaynak Cargo: ${CARGO_VER})"
  if [[ "${AVER}" != "${CARGO_VER}" ]]; then
    gaps+=("Faz3: Applications ${AVER} ≠ kaynak ${CARGO_VER} — env workaround veya yeni build şart")
  fi
fi

EXPLORER_UP=0
SMOKE_DONE=0
if pgrep -fl "Lertivaint Explorer" >/dev/null 2>&1; then
  EXPLORER_UP=1
  echo "  Explorer: çalışıyor"
else
  echo "  Explorer: kapalı"
fi

if [[ "${DO_SMOKE}" -eq 1 && "${DO_LAUNCH}" -eq 1 && "${EXPLORER_UP}" -eq 0 ]]; then
  echo ""
  echo "--- Faz2 önce: bundled smoke (launch öncesi) ---"
  set +e
  LERTIVAINT_SANDBOX_ENFORCE=0 \
    bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "https://example.com/" 2>&1 | tail -n 8
  smoke_rc=$?
  set -e
  echo "  smoke_rc=${smoke_rc}"
  [[ "${smoke_rc}" -eq 0 ]] || gaps+=("Faz2: bundled smoke FAIL — CEF stage/ICU")
  SMOKE_DONE=1
fi

if [[ "${DO_LAUNCH}" -eq 1 ]]; then
  echo ""
  echo "--- launch: daily-driver ---"
  osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
  sleep 2
  pkill -x explorer-desktop 2>/dev/null || true
  sleep 1
  export LERTIVAINT_SANDBOX_ENFORCE=0
  export LERTIVAINT_PRODUCTION_SANDBOX=0
  open -a "${APP}"
  EXPLORER_UP=1
  echo "  Açıldı (SANDBOX_ENFORCE=0 PRODUCTION_SANDBOX=0)"
  echo "  → omnibox: https://example.com ve Enter (15 sn içinde)"
  sleep 15
fi

echo ""
echo "--- explorer-osr-last-nav ---"
if [[ -f "${NAV}" ]]; then
  python3 -m json.tool "${NAV}" 2>/dev/null | head -40 || cat "${NAV}"
  set +e
  nv="$(nav_verdict)"
  nv_rc=$?
  set -e
  echo ""
  echo "  nav_verdict: ${nv:-?} (rc=${nv_rc})"
  case "${nv:-}" in
    GREEN*) echo "  Faz0: OK" ;;
    RED*) echo "  Faz0: FAIL — bash scripts/mac-explorer-open-daily-driver.sh"; gaps+=("Faz0: nav kırmızı (A) — daily-driver + Üretim sandbox KAPALI") ;;
    YELLOW*) gaps+=("Faz0: nav sarı — CEF reset veya yenile") ;;
    *) gaps+=("Faz0: nav kaydı yok/eksik — omnibox navigate") ;;
  esac
else
  echo "  yok: ${NAV}"
  gaps+=("Faz0: omnibox → URL sonra tekrar runbook")
fi

if [[ -x "${ROOT}/scripts/mac-explorer-black-screen-triage.sh" ]]; then
  echo ""
  echo "--- black-screen-triage (özet) ---"
  set +e
  bash "${ROOT}/scripts/mac-explorer-black-screen-triage.sh" "${APP}" 2>&1 | tail -n 12
  set -e
fi

section "FAZ 1 — repo scriptleri (#1277)"
echo "  Komutlar (merge sonrası git pull):"
echo "    bash scripts/mac-explorer-open-daily-driver.sh"
echo "    bash scripts/mac-explorer-black-screen-triage.sh"
echo "    bash scripts/mac-explorer-read-osr-nav-diag.sh"

section "FAZ 2 — motor smoke (GUI'den bağımsız)"
if [[ "${DO_SMOKE}" -eq 1 && "${SMOKE_DONE}" -eq 1 ]]; then
  echo "  (yukarıda launch öncesi koşuldu)"
elif [[ "${DO_SMOKE}" -eq 1 ]]; then
  if [[ "${EXPLORER_UP}" -eq 1 ]]; then
    echo "  ATLANDI: Explorer açık (⌘Q sonra --smoke veya --launch ile birlikte)"
    gaps+=("Faz2: smoke için Explorer kapalı — tek başına: osascript quit sonra --smoke")
  else
    set +e
    LERTIVAINT_SANDBOX_ENFORCE=0 \
      bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "https://example.com/" 2>&1 | tail -n 8
    smoke_rc=$?
    set -e
    echo "  smoke_rc=${smoke_rc}"
    if [[ "${smoke_rc}" -ne 0 ]]; then
      gaps+=("Faz2: bundled smoke FAIL — CEF stage/ICU")
    fi
  fi
else
  echo "  (atlandı; çalıştırmak için: ...runbook.sh --smoke  Explorer kapalıyken)"
fi
echo "  Not: smoke rc=0 iken 'navigation_committed not found' parse satırı çoğu zaman gürültüdür."

section "FAZ 3 — tam çözüm: yeni .app (Intel Big Sur)"
echo "  git pull ≠ Applications güncellemesi. Sıra:"
echo ""
echo "  cd \"${ROOT}\""
echo "  git checkout main && git pull origin main"
echo "  bash scripts/mac-sync-main-for-vitrin.sh"
echo "  bash scripts/mac-vitrin-publish-cef-auto.sh"
echo "  bash scripts/mac-explorer-apply-local-build.sh"
echo "  bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""
echo ""
echo "  Dock testi (yeni binary sonrası):"
echo "    osascript -e 'quit app \"Lertivaint Explorer\"'"
echo "    sleep 2"
echo "    open -a \"${APP}\""
echo "    bash scripts/mac-explorer-read-osr-nav-diag.sh"

if [[ -x "${ROOT}/scripts/mac-explorer-terminal-selftest.sh" ]]; then
  echo ""
  echo "--- terminal-selftest (repo ↔ Applications) ---"
  set +e
  bash "${ROOT}/scripts/mac-explorer-terminal-selftest.sh" 2>&1 | tail -n 25
  set -e
fi

if [[ "${DO_DOCK_PROBE}" -eq 1 ]]; then
  echo ""
  echo "--- dock-probe (env YOK) ---"
  if [[ "${AVER:-}" != "${CARGO_VER}" ]] && [[ "${AVER:-}" != "?" ]]; then
    echo "  UYARI: eski .app ile dock-probe muhtemelen RED (A); yalnızca Faz3 sonrası anlamlı."
  fi
  osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
  sleep 2
  open -a "${APP}"
  echo "  → omnibox https://example.com (20 sn)"
  sleep 20
  bash "${ROOT}/scripts/mac-explorer-read-osr-nav-diag.sh" || true
  set +e
  nav_verdict || true
  set -e
fi

section "FAZ 4 — Faz C sandbox checklist (yeşil binary sonrası)"
if [[ -f "${SANDBOX}" ]]; then
  python3 - <<'PY' "${SANDBOX}"
import json, sys
j = json.load(open(sys.argv[1]))
keys = (
    "field_completeness_percent",
    "field_tier",
    "sandbox_enforce_effective",
    "macos_seatbelt_effective",
    "macos_embedded_cef_in_app",
    "active_site_slots",
    "site_per_process_enforced",
    "production_sandbox_effective",
)
for k in keys:
    if k in j:
        print(f"  {k}: {j.get(k)}")
PY
else
  echo "  EKSIK: ${SANDBOX}"
  echo "  Explorer → Geliştirici hub → Sandbox saha dışa aktar"
  gaps+=("Faz4: cpf5-sandbox-status-last.json yok")
fi
echo ""
echo "  Faz C adımları:"
echo "    1) Faz3 binary + env'siz nav GREEN"
echo "    2) Ayarlar → Üretim sandbox AÇ → ⌘Q → open -a (Dock)"
echo "    3) Hub export yenile → field_completeness ~75% hedef (enforce+site)"
echo "    4) bash scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh \"${APP}\""
echo "  Geri dönüş: Üretim sandbox KAPALI + daily-driver"

section "EKSİKLER ÖZETİ (koda/ship'e göre düzenle)"
if [[ "${#gaps[@]}" -eq 0 ]]; then
  echo "  (otomatik gap yok — triyaj SONUÇ ve nav_verdict nihai)"
else
  i=1
  for g in "${gaps[@]}"; do
    echo "  ${i}. ${g}"
    i=$((i + 1))
  done
fi

echo ""
echo "Hızlı kopya (Faz0 şimdi):"
echo "  osascript -e 'quit app \"Lertivaint Explorer\"'"
echo "  sleep 2"
echo "  bash scripts/mac-explorer-open-daily-driver.sh"
echo "  bash scripts/mac-explorer-read-osr-nav-diag.sh"
echo ""
echo "Tam runbook: bash scripts/mac-explorer-intel-black-screen-runbook.sh --pull --smoke --launch"