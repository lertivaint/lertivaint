#!/usr/bin/env bash
# Intel / gömülü dmg — tek terminal raporu (çıktıyı agent'a yapıştırın).
#
#   bash scripts/mac-explorer-intel-paste-report.sh
#   bash scripts/mac-explorer-intel-paste-report.sh --refresh   # Explorer kapat + parity JSON yenile
#   bash scripts/mac-explorer-intel-paste-report.sh --smoke     # + bundled CEF smoke (Explorer kapalı)
#   bash scripts/mac-explorer-intel-paste-report.sh --sandbox   # CPF-5 terminal %100 export + signoff
#   bash scripts/mac-explorer-intel-paste-report.sh --devtools  # CPF-8 terminal %100 export + signoff
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${APP:-/Applications/Lertivaint Explorer.app}"
SUPPORT="${HOME}/Library/Application Support/lertivaint"

DO_REFRESH=0
DO_SMOKE=0
DO_SANDBOX=0
DO_DEVTOOLS=0

for arg in "$@"; do
  case "${arg}" in
    --refresh) DO_REFRESH=1 ;;
    --smoke) DO_SMOKE=1 ;;
    --sandbox) DO_SANDBOX=1 ;;
    --devtools) DO_DEVTOOLS=1 ;;
    -h | --help)
      sed -n '1,12p' "$0"
      exit 0
      ;;
    *.app)
      APP="${arg}"
      ;;
  esac
done

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "HATA: yalnızca macOS"
  exit 2
fi

node "${ROOT}/scripts/verify-mac-osr-intel-paste-program-bridge.mjs"

quit_explorer() {
  osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
  pkill -x explorer-desktop 2>/dev/null || true
  pkill -f "explorer-renderer" 2>/dev/null || true
  sleep 2
}

if [[ "${DO_REFRESH}" -eq 1 ]]; then
  quit_explorer
  if [[ "${DO_DEVTOOLS}" -eq 1 ]] && [[ -f "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" ]]; then
    bash "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" "${APP}" || true
  elif [[ "${DO_SANDBOX}" -eq 1 ]] && [[ -f "${ROOT}/scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh" ]]; then
    bash "${ROOT}/scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh" "${APP}" || true
  else
    bash "${ROOT}/scripts/mac-explorer-export-operator-parity-json.sh" "${APP}" || true
  fi
fi

if [[ "${DO_SMOKE}" -eq 1 ]]; then
  if pgrep -fl "Lertivaint Explorer" 2>/dev/null | grep -q .; then
    echo "[paste-report] --smoke atlandı: Explorer açık"
  else
  LERTIVAINT_SANDBOX_ENFORCE=0 \
    bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "https://example.com/" \
    2>&1 | tail -n 6 || true
  fi
fi

echo "BEGIN_AGENT_PASTE_REPORT"
echo "=== mac-explorer-intel-paste-report ==="
echo "osr_paste_program_bridge: mac-osr-intel-paste-program-bridge-p20-v1"
echo "generated_utc: $(date -u '+%Y-%m-%dT%H:%M:%SZ')"
echo "repo: ${ROOT}"
echo "git: $(git -C "${ROOT}" rev-parse --short HEAD 2>/dev/null || echo '?')"
echo "app: ${APP}"
echo "machine: $(uname -m) macos=$(sw_vers -productVersion 2>/dev/null || echo '?')"
echo "flags: refresh=${DO_REFRESH} smoke=${DO_SMOKE} sandbox=${DO_SANDBOX} devtools=${DO_DEVTOOLS}"
echo ""

python3 - <<'PY' "${SUPPORT}" "${APP}" "${ROOT}"
import json, os, subprocess, sys, glob
from datetime import datetime

support, app, root = sys.argv[1], sys.argv[2], sys.argv[3]

def sec(title):
    print(f"\n--- {title} ---")

def load_json(path):
    if not os.path.isfile(path):
        return None
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except Exception as e:
        return {"_parse_error": str(e)}

def nav_verdict(d):
    if not d:
        return "MISSING"
    ok = bool(d.get("ok"))
    fw = int(d.get("frame_width") or 0)
    err = d.get("err") or ""
    blank = d.get("shm_blank_ratio")
    if ok and fw > 0:
        if blank is not None and float(blank) >= 0.92:
            return "YELLOW blank_shm"
        return "GREEN motor_ok"
    if not ok and ("navigation_committed" in str(err) or fw == 0):
        return "RED A_renderer_death"
    return "YELLOW indeterminate"

def rubric_from_sandbox(j):
    if not j or "_parse_error" in j:
        return None
    cef = bool(j.get("cef_runtime_ready"))
    helper = bool(j.get("cef_subprocess_helper_ready"))
    spp = bool(j.get("site_per_process_enforced"))
    slots = int(j.get("active_site_slots") or 0)
    enforce = bool(j.get("sandbox_enforce_effective"))
    seat = bool(j.get("macos_seatbelt_effective"))
    sdl = bool(j.get("sdl_production_ready"))
    perms = bool(j.get("site_permission_catalog_ready"))
    score = 25
    parts = [("+25", "base")]
    if cef:
        score += 10
        parts.append(("+10", "cef_runtime_ready"))
    if helper:
        score += 10
        parts.append(("+10", "cef_subprocess_helper_ready"))
    if spp and slots > 0:
        score += 10
        parts.append(("+10", f"site_isolation slots={slots}"))
    else:
        parts.append(("+0", f"site_isolation (enforced={spp} slots={slots})"))
    if enforce:
        score += 15
        parts.append(("+15", "sandbox_enforce_effective"))
    else:
        parts.append(("+0", "sandbox_enforce_effective"))
    if seat:
        score += 15
        parts.append(("+15", "macos_seatbelt_effective"))
    else:
        parts.append(("+0", "macos_seatbelt_effective"))
    if sdl:
        score += 10
        parts.append(("+10", "sdl_production_ready"))
    if perms:
        score += 5
        parts.append(("+5", "site_permission_catalog_ready"))
    score = min(score, 100)
    return score, parts, int(j.get("field_completeness_percent") or 0)

sec("1) Süreçler")
for pat in ("Lertivaint Explorer", "explorer-renderer", "explorer-desktop"):
    try:
        out = subprocess.check_output(["pgrep", "-fl", pat], text=True, stderr=subprocess.DEVNULL)
        print(pat + ": RUNNING")
        for line in out.strip().split("\n")[:3]:
            print("  ", line[:120])
    except subprocess.CalledProcessError:
        print(pat + ": (yok)")

sec("2) Nav / OSR")
nav = load_json(os.path.join(support, "explorer-osr-last-nav.json"))
gui = load_json(os.path.join(support, "explorer-osr-smoke-result.json"))
print("nav_verdict:", nav_verdict(nav))
if nav:
    for k in ("ok", "url", "frame_width", "frame_height", "shm_blank_ratio", "paint_backend", "shell_fix_wave"):
        if k in nav:
            v = nav[k]
            if k == "paint_backend" and isinstance(v, str) and len(v) > 72:
                v = v[:72] + "..."
            print(f"  {k}: {v}")
if gui:
    print("gui_smoke:", {k: gui.get(k) for k in ("ok", "chain_one_to_one", "shm_blank_ratio", "matrix_profile", "surface_visible")})

sec("3) Stamps (günlük kapılar)")
for name in (
    "shell-daily-smoke.ok",
    "shell-kill-restore-smoke.ok",
    "shell-multi-window-golden.ok",
    "intel-field-saha-suite-last.json",
    "cpf5-sandbox-field-100-signoff-last.json",
    "cpf8-devtools-field-100-signoff-last.json",
    "mac-osr-tab-sync-signoff.ok",
    "mac-osr-three-layer-program-signoff.ok",
    "mac-madde1-three-layer-100.ok",
    "mac-madde2-tab-race-100.ok",
    "mac-madde3-fluidity-truth-100.ok",
    "mac-madde4-distribution-wave-100.ok",
    "mac-madde5-nav-meta-guard-100.ok",
    "mac-faz4-cpf3-fluidity-field.ok",
):
    p = os.path.join(support, name)
    if os.path.isfile(p):
        st = os.stat(p)
        print(f"  OK {name} ({st.st_size} bytes, mtime={datetime.fromtimestamp(st.st_mtime).isoformat(timespec='seconds')})")
        if name.endswith(".ok"):
            with open(p, encoding="utf-8") as f:
                print("    ", f.read().strip()[:80])
    else:
        print(f"  -- {name}")

sec("3b) Saha signoff (terminal kapısı)")
for label, fname in (
    ("CPF-5", "cpf5-sandbox-field-100-signoff-last.json"),
    ("CPF-8", "cpf8-devtools-field-100-signoff-last.json"),
    ("OSR tab sync", "explorer-osr-daily-driver-signoff-last.json"),
    ("OSR three-layer", "explorer-osr-three-layer-program-record-last.json"),
):
    j = load_json(os.path.join(support, fname))
    if not j:
        print(f"  {label}: -- (terminal signoff yok)")
        continue
    pct = j.get("field_completeness_percent")
    tier = j.get("field_tier")
    rec = j.get("recorded_at_ms")
    rec_s = datetime.fromtimestamp(rec / 1000).isoformat(timespec="seconds") if rec else "?"
    extra = ""
    if fname == "explorer-osr-three-layer-program-record-last.json":
        extra = (
            f" three_layer={j.get('three_layer_program_signoff_contract')} "
            f"tab_sync_prog={j.get('tab_sync_program_complete_contract')}"
        )
    print(f"  {label}: pct={pct} tier={tier} (kayıt {rec_s}){extra}")
print(
    "  Not: bölüm 4/5 günlük headless export (Dock, sandbox=kapalı) — "
    "signoff ile farklı olması beklenir; tam ölçüm: cpf5/cpf8 *-field-100-terminal.sh"
)

sec("4) Parity yüzdeleri (cpf3…9)")
programs = [
    ("CPF-3 fluidity", "cpf3-fluidity-status-last.json"),
    ("CPF-5 sandbox", "cpf5-sandbox-status-last.json"),
    ("CPF-6 web-compat", "cpf6-web-compat-status-last.json"),
    ("CPF-7 extensions", "cpf7-extensions-status-last.json"),
    ("CPF-8 devtools", "cpf8-devtools-status-last.json"),
    ("CPF-9 sync", "cpf9-sync-status-last.json"),
]
for label, fname in programs:
    j = load_json(os.path.join(support, fname))
    if j is None:
        print(f"  {label}: eksik ({fname})")
        continue
    pct = j.get("field_completeness_percent")
    tier = j.get("field_tier")
    extra = ""
    if fname == "cpf3-fluidity-status-last.json":
        fused = j.get("fused_hz_estimate")
        felt = j.get("felt_fluidity_estimate_percent")
        live_n = j.get("live_frame_sample_count")
        if fused is not None:
            extra = f" saha_fused_hz={fused} felt={felt} live_samples={live_n}"
        if pct is None and fused is not None:
            extra += " (pct=null günlük export — Hz saha truth)"
    elif fname == "cpf5-sandbox-status-last.json":
        extra = (
            f" enforce={j.get('sandbox_enforce_effective')} "
            f"seatbelt={j.get('macos_seatbelt_effective')} "
            f"embedded={j.get('macos_embedded_cef_in_app')} "
            f"slots={j.get('active_site_slots')}"
        )
    elif fname == "cpf8-devtools-status-last.json":
        extra = (
            f" gate={j.get('production_gate_ready')} "
            f"strict={j.get('strict_enabled')} "
            f"inspect={j.get('inspect_fixture_catalog_ready')}"
        )
    print(f"  {label}: pct={pct} tier={tier}{extra}")

sec("5) CPF-5 sandbox rubrik (100 hedef)")
sb = load_json(os.path.join(support, "cpf5-sandbox-status-last.json"))
r = rubric_from_sandbox(sb)
if r:
    calc, parts, exported = r
    print(f"  exported_field_completeness_percent: {exported}")
    print(f"  recalc_from_json: {calc} {'(UYUM)' if calc == exported else '(exported≠recalc — export yenile)'}")
    for pts, note in parts:
        print(f"    {pts} {note}")
    gap_pts = 100 - calc
    print(f"  → 100 için kalan rubrik puanı: {gap_pts}")
    sf = load_json(os.path.join(support, "cpf5-sandbox-field-100-signoff-last.json"))
    sf_pct = int(sf.get("field_completeness_percent") or 0) if sf else 0
    if sf_pct >= 95 and calc < sf_pct:
        print(
            f"  saha signoff ≥{sf_pct}% ({sf.get('field_tier')}) — günlük export {calc}% "
            "(production_sandbox_enabled=False); Dock için bu normal"
        )
    elif calc < 95:
        print("  Eksik bayraklar (tipik Intel 0.0.43 gömülü):")
        if sb and not sb.get("site_per_process_enforced"):
            print("    - site isolation: 2 origin sekmesi + active_site_slots≥2")
        if sb and not sb.get("sandbox_enforce_effective"):
            print("    - enforce (+15): üretim build / PR #1276+; günlük: enforce=0 + daily-driver")
        if sb and not sb.get("macos_seatbelt_effective"):
            print("    - seatbelt (+15): LERTIVAINT_MACOS_SEATBELT_RENDERER=1 veya yeni dmg")
else:
    print("  cpf5-sandbox-status-last.json yok — bash script --refresh veya Hub export")

def rubric_from_devtools(j):
    if not j or "_parse_error" in j:
        return None
    inspect = bool(j.get("inspect_fixture_catalog_ready"))
    secure = bool(j.get("secure_defaults_floor_ready"))
    c11 = bool(j.get("c11_fixture_floor_ready"))
    settings = bool(j.get("settings_engine_surface_ready"))
    defaults = bool(j.get("defaults_secure_when_off"))
    gate = bool(j.get("production_gate_ready"))
    score = 30
    parts = [("+30", "base")]
    if inspect:
        score += 10
        parts.append(("+10", "inspect_fixture_catalog"))
    else:
        parts.append(("+0", "inspect_fixture_catalog"))
    if secure:
        score += 10
        parts.append(("+10", "secure_defaults_floor"))
    else:
        parts.append(("+0", "secure_defaults_floor"))
    if c11:
        score += 10
        parts.append(("+10", "c11_fixture_floor"))
    if settings:
        score += 10
        parts.append(("+10", "settings_engine_surface"))
    if defaults:
        score += 15
        parts.append(("+15", "defaults_secure_when_off"))
    else:
        parts.append(("+0", "defaults_secure_when_off"))
    if gate:
        score += 15
        parts.append(("+15", "production_gate_ready"))
    else:
        parts.append(("+0", "production_gate_ready (strict+ack)"))
    score = min(score, 100)
    return score, parts, int(j.get("field_completeness_percent") or 0)

sec("5b) CPF-8 devtools rubrik (100 hedef)")
dt = load_json(os.path.join(support, "cpf8-devtools-status-last.json"))
rd = rubric_from_devtools(dt)
if rd:
    calc, parts, exported = rd
    print(f"  exported_field_completeness_percent: {exported}")
    print(f"  recalc_from_json: {calc} {'(UYUM)' if calc == exported else '(exported≠recalc — export yenile)'}")
    for pts, note in parts:
        print(f"    {pts} {note}")
    print(f"  → 100 için kalan rubrik puanı: {100 - calc}")
    df = load_json(os.path.join(support, "cpf8-devtools-field-100-signoff-last.json"))
    df_pct = int(df.get("field_completeness_percent") or 0) if df else 0
    if df_pct >= 95 and calc < df_pct:
        print(
            f"  saha signoff ≥{df_pct}% ({df.get('field_tier')}) — günlük export {calc}% "
            "(strict+gate kapalı); tam ölçüm terminal script ile yapıldı"
        )
    elif calc < 100 and dt and not dt.get("production_gate_ready"):
        print("  Eksik: production_gate (+15) — bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh")
else:
    print("  cpf8-devtools-status-last.json yok")

sec("6) CPF-5 saha operatör dosyaları (R2…R8)")
for fname, note in (
    ("cpf5-cef-helper-smoke-last.json", "R2 helper"),
    ("cpf5-site-isolation-smoke-last.json", "R3 isolation"),
    ("cpf5-security-panel-smoke-last.json", "R4 security panel"),
    ("cpf5-seatbelt-smoke-last.json", "R5 seatbelt"),
    ("cpf5-sandbox-program-signoff-last.json", "R6 program"),
    ("cpf5-sandbox-field-100-signoff-last.json", "R8 SF-6"),
):
    p = os.path.join(support, fname)
    print(f"  {'OK' if os.path.isfile(p) else '--'} {fname} ({note})")

persist = load_json(os.path.join(support, "profiles/default/shell-state.json"))
if persist:
    settings = persist.get("shell_settings") or {}
    print("persist production_sandbox_enabled:", settings.get("production_sandbox_enabled"))

sec("7) Ship-lock özeti (repo verify, hızlı)")
checks = [
    ("verify-shell-chrome-p9-s80", os.path.join(root, "scripts/verify-shell-chrome-p9-s80.mjs")),
    ("verify-cpf5-sandbox-r0-baseline", os.path.join(root, "scripts/verify-cpf5-sandbox-r0-baseline.mjs")),
    ("verify-cpf5-sandbox-sf6-field-100", os.path.join(root, "scripts/verify-cpf5-sandbox-sf6-field-100-signoff.mjs")),
]
for name, script in checks:
    if not os.path.isfile(script):
        print(f"  {name}: script yok")
        continue
    try:
        subprocess.run(["node", script], cwd=root, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, timeout=180)
        print(f"  {name}: OK")
    except subprocess.CalledProcessError as e:
        err = (e.stderr or b"").decode("utf-8", "replace").strip().split("\n")[-1][:200]
        print(f"  {name}: FAIL ({err})")
    except Exception as e:
        print(f"  {name}: SKIP ({e})")

sec("8) Sonraki komutlar (sıra)")
faz9_stamp = os.path.join(support, "mac-faz9-intel-daily-ship-gate-field.ok")
madde1_stamp = os.path.join(support, "mac-madde1-three-layer-100.ok")
madde2_stamp = os.path.join(support, "mac-madde2-tab-race-100.ok")
madde3_stamp = os.path.join(support, "mac-madde3-fluidity-truth-100.ok")
madde4_stamp = os.path.join(support, "mac-madde4-distribution-wave-100.ok")
madde5_stamp = os.path.join(support, "mac-madde5-nav-meta-guard-100.ok")
faz8_stamp = os.path.join(support, "mac-faz8-intel-autopilot-field.ok")
faz7_stamp = os.path.join(support, "mac-faz7-daily-lock-field.ok")
if os.path.isfile(madde5_stamp):
    print("  Madde 5 nav meta guard: %100 (mac-madde5-nav-meta-guard-100.ok)")
    print("  Intel beş madde planı: TAMAM (Madde 1–5 stamp)")
elif os.path.isfile(madde4_stamp):
    print("  Madde 5 nav meta: bekliyor — bash scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp")
if os.path.isfile(madde4_stamp):
    print("  Madde 4 dağıtım döngüsü: %100 (mac-madde4-distribution-wave-100.ok)")
elif os.path.isfile(madde3_stamp):
    print("  Madde 4 dağıtım: bekliyor — bash scripts/mac-explorer-madde4-distribution-wave-100-field.sh --check --stamp")
if os.path.isfile(madde3_stamp):
    print("  Madde 3 CPF-3 fluidity truth: %100 (mac-madde3-fluidity-truth-100.ok)")
elif os.path.isfile(madde2_stamp):
    print("  Madde 3 CPF-3: bekliyor — bash scripts/mac-explorer-madde3-fluidity-truth-100-field.sh --check --stamp")
if os.path.isfile(madde2_stamp):
    print("  Madde 2 tab race / P0: %100 (mac-madde2-tab-race-100.ok)")
elif os.path.isfile(madde1_stamp):
    print("  Madde 2 tab race / P0: bekliyor — bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check --stamp")
if os.path.isfile(madde1_stamp):
    print("  Madde 1 üç katman: %100 (mac-madde1-three-layer-100.ok)")
elif os.path.isfile(faz9_stamp):
    print("  Madde 1 üç katman: bekliyor — bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check --stamp")
if os.path.isfile(faz9_stamp):
    print("  Intel Faz 0→9: TAMAM (mac-faz9-intel-daily-ship-gate-field.ok)")
    print("  Günlük açılış: bash scripts/mac-explorer-open-daily-driver.sh")
    print("  Baseline: bash scripts/mac-explorer-field-baseline.sh")
    print("  Rapor yenile: bash scripts/mac-explorer-intel-paste-report.sh --refresh")
elif os.path.isfile(faz8_stamp):
    print("  Intel Faz 0→8: TAMAM (mac-faz8-intel-autopilot-field.ok)")
    print("  Faz 9 ship gate: bash scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh")
    print("  Tur: bash scripts/mac-explorer-intel-daily-ship-gate.sh \"/Applications/Lertivaint Explorer.app\"")
    print("  Günlük açılış: bash scripts/mac-explorer-open-daily-driver.sh")
    print("  Baseline: bash scripts/mac-explorer-field-baseline.sh")
    print("  Rapor yenile: bash scripts/mac-explorer-intel-paste-report.sh --refresh")
elif os.path.isfile(faz7_stamp):
    print("  Intel Faz 0→7: TAMAM (mac-faz7-daily-lock-field.ok)")
    print("  Faz 8 autopilot: bash scripts/mac-explorer-faz8-intel-autopilot-field.sh")
    print("  Tur: bash scripts/mac-explorer-intel-operator-autopilot.sh")
    print("  Günlük açılış: bash scripts/mac-explorer-open-daily-driver.sh")
    print("  Baseline: bash scripts/mac-explorer-field-baseline.sh")
    print("  Rapor yenile: bash scripts/mac-explorer-intel-paste-report.sh --refresh")
else:
    print("  Faz 0 baseline: bash scripts/mac-explorer-field-baseline.sh")
    print("  Faz 2 tab race: bash scripts/mac-explorer-faz2-tab-race-field.sh --check")
    print("  Faz 3 UI canvas: bash scripts/mac-explorer-faz3-ui-canvas-field.sh --check --stamp")
    print("  Faz 4 CPF-3 Hz: bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh --check --stamp")
    print("  Faz 5 parity dual: bash scripts/mac-explorer-faz5-parity-dual-field.sh --check --stamp")
    print("  Faz 6 CPF 6-9: bash scripts/mac-explorer-faz6-cpf-parity-field.sh --check --stamp")
    print("  Faz 7 daily lock: bash scripts/mac-explorer-faz7-daily-lock-field.sh --check --stamp")
    print("  Günlük açılış: bash scripts/mac-explorer-open-daily-driver.sh")
    print("  Rapor yenile:  bash scripts/mac-explorer-intel-paste-report.sh --refresh")
print("  Sandbox %100: bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh")
print("  DevTools %100: bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh")
print("  Tam autopilot: bash scripts/mac-explorer-intel-operator-autopilot.sh [--faz-c]")
PY

if [[ "${DO_DEVTOOLS}" -eq 1 ]] && [[ "${DO_REFRESH}" -eq 0 ]]; then
  echo ""
  echo "--- cpf8 terminal field %100 ---"
  set +e
  bash "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" "${APP}" 2>&1 | tail -n 30
  set -u
elif [[ "${DO_SANDBOX}" -eq 1 ]] && [[ "${DO_REFRESH}" -eq 0 ]]; then
  echo ""
  echo "--- cpf5 terminal field %100 ---"
  set +e
  bash "${ROOT}/scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh" "${APP}" 2>&1 | tail -n 30
  set -u
fi

echo ""
echo "END_AGENT_PASTE_REPORT"
echo ""
echo "Kopyala: BEGIN_AGENT_PASTE_REPORT … END_AGENT_PASTE_REPORT arası"