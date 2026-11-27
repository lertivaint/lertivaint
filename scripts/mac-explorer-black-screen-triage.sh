#!/usr/bin/env bash
# Siyah viewport — tek terminal raporu (madde madde kök neden).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
NAV="${SUPPORT}/explorer-osr-last-nav.json"
SANDBOX="${SUPPORT}/cpf5-sandbox-status-last.json"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

echo "=== mac-explorer-black-screen-triage ==="
echo "app: ${APP}"
echo ""

verdict="unknown"
echo "--- 1) Explorer süreci ---"
if pgrep -fl "Lertivaint Explorer" >/dev/null 2>&1; then
  echo "running: evet (smoke için önce ⌘Q önerilir)"
else
  echo "running: hayır"
fi
echo ""

echo "--- 2) Son canlı nav (explorer-osr-last-nav.json) ---"
if [[ ! -f "${NAV}" ]]; then
  echo "yok → omnibox navigate sonra: bash scripts/mac-explorer-read-osr-nav-diag.sh"
  verdict="no_nav_record"
else
  python3 -m json.tool "${NAV}" 2>/dev/null || cat "${NAV}"
fi
echo ""

echo "--- 3) Sandbox / enforce (cpf5-sandbox-status-last.json) ---"
if [[ -f "${SANDBOX}" ]]; then
  python3 - <<'PY' "${SANDBOX}" || true
import json, sys
j = json.load(open(sys.argv[1]))
print("enforce_effective:", j.get("sandbox_enforce_effective"))
print("seatbelt_effective:", j.get("macos_seatbelt_effective"))
print("embedded:", j.get("macos_embedded_cef_in_app"))
print("field:", j.get("field_completeness_percent"), "%", j.get("field_tier"))
PY
else
  echo "export yok → Hub: Sandbox saha dışa aktar"
fi
echo ""

echo "--- 4) Hızlı motor smoke (Explorer KAPALI olmalı) ---"
if pgrep -fl "Lertivaint Explorer" >/dev/null 2>&1; then
  echo "atlandı: Explorer açık"
else
  set +e
  LERTIVAINT_SANDBOX_ENFORCE=0 bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" \
    "${APP}" "https://example.com/" 2>&1 | tail -n 4
  smoke_rc=$?
  set -e
  echo "smoke_rc=${smoke_rc}"
fi
echo ""

echo "--- 5) Karar ---"
python3 - <<'PY' "${NAV}" "${SANDBOX}" "${APP}"
import json, sys

nav_path, sand_path, app_path = sys.argv[1], sys.argv[2], sys.argv[3]
verdict = "unknown"
lines = []

if not __import__("os").path.isfile(nav_path):
    verdict = "no_nav_record"
    lines.append("Omnibox → URL → bash scripts/mac-explorer-read-osr-nav-diag.sh")
else:
    nav = json.load(open(nav_path))
    sand = {}
    try:
        sand = json.load(open(sand_path))
    except Exception:
        pass
    ok = bool(nav.get("ok"))
    err = nav.get("err") or ""
    fw = int(nav.get("frame_width") or 0)
    blank = nav.get("shm_blank_ratio")
    enforce = sand.get("sandbox_enforce_effective")
    seat = sand.get("macos_seatbelt_effective")
    embedded = sand.get("macos_embedded_cef_in_app")

    bad_combo = embedded and enforce and not seat
    nav_renderer_death = not ok and ("navigation_committed" in err or fw == 0)
    if bad_combo or (nav_renderer_death and enforce):
        verdict = "A_enforce_renderer_death"
        lines += [
            "Kök neden: enforce açık + seatbelt kapalı (gömülü 0.0.43) → renderer ölür.",
            "osascript -e 'quit app \"Lertivaint Explorer\"'",
            "bash scripts/mac-explorer-open-daily-driver.sh",
            "Ayarlar → Üretim sandbox KAPALI → ⌘Q → daily-driver tekrar",
            "Kalıcı: https://github.com/lertivaint/lertivaint/pull/1276 yeni dmg",
        ]
    elif nav_renderer_death and not enforce:
        verdict = "C_renderer_nav_fail_sandbox_off"
        prod_off = sand.get("sandbox_enforcement_enabled") is False
        lines += [
            "Son nav başarısız; sandbox enforce KAPALI (persist/settings ile uyumlu).",
            "Eski karar A_enforce değil: CEF oturumu, kapalı smoke veya eski UI/kod dalı.",
            "osascript -e 'quit app \"Lertivaint Explorer\"'",
            "LERTIVAINT_RESET_CEF=1 bash scripts/mac-explorer-reset-shell-state.sh",
            "bash scripts/mac-explorer-apply-local-build.sh  # fix-settings dalı UI",
            f"Explorer kapalıyken: bash scripts/mac-explorer-bundled-renderer-smoke.sh \"{app_path}\" https://example.com/",
            "Sonra example.com → Bing; kırık sekme (bing) kapat veya yeni sekme",
        ]
        if prod_off:
            lines.append("(cpf5: sandbox_enforcement_enabled=false — üretim sandbox zaten kapalı)")
    elif ok and fw > 0:
        hi_blank = blank is not None and float(blank) >= 0.92
        low_blank = blank is not None and float(blank) < 0.92
        reject = nav.get("ui_would_reject_shm")
        if hi_blank:
            verdict = "B_blank_shm_frame"
            lines += ["Boş SHM; sekmede yenile veya publish ile #1276 paint pump"]
        elif low_blank and reject is not True:
            verdict = "GREEN_motor_ok"
            lines += [
                "Motor + SHM içerik OK (ok:true, shm_blank_ratio düşük).",
                "Canvas hâlâ siyahsa: aktif sekmede omnibox Enter, ⌘R veya başka sekmeye geç.",
                "Günlük açılış: bash scripts/mac-explorer-open-daily-driver.sh",
                "Dock/env’siz kalıcı: Faz3 publish + apply-local-build",
            ]
        else:
            verdict = "B_motor_ok_canvas_black"
            lines += [
                "Motor OK (ok:true, kare var); canvas siyah → UI/OSR present.",
                "Aktif sekme: omnibox Enter veya yenile",
                "Dock/launchd yerine: bash scripts/mac-explorer-open-daily-driver.sh",
                "Kalıcı UI: publish main + apply-local-build",
            ]
    else:
        verdict = "nav_indeterminate"
        lines.append("LERTIVAINT_RESET_CEF=1 bash scripts/mac-explorer-reset-shell-state.sh")

print(f"SONUÇ: {verdict}")
print()
for L in lines:
    print(L)
print()
print("Günlük açılış: bash scripts/mac-explorer-open-daily-driver.sh")
PY