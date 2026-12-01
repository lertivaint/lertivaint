#!/usr/bin/env bash
# AR-0 — Mimari & güvenilirlik ölçümü (tek tur, operatör kopyala-yapıştır).
#
#   bash scripts/mac-explorer-intel-ar0-reliability-baseline.sh
#   bash scripts/mac-explorer-intel-ar0-reliability-baseline.sh "/Applications/Lertivaint Explorer.app"
#
# Explorer açık olabilir (yalnızca okuma + baseline). sync/nav JSON için en az bir kez OSR
# sekmesinde gezinmiş olun; yoksa G1/G2 "eksik veri" der.
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
CONTRACT="mac-explorer-intel-ar0-reliability-v1"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${DEFAULT_APP}"
for arg in "$@"; do
  if [[ "${arg}" == *".app"* ]]; then
    APP="${arg}"
  fi
done

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "HATA: yalnızca macOS"
  exit 2
fi

SUPPORT="${HOME}/Library/Application Support/lertivaint"
RECORD="${SUPPORT}/intel-ar0-reliability-last.json"
SYNC_JSON="${SUPPORT}/explorer-osr-tab-sync.json"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
BIN="${APP}/Contents/MacOS/explorer-desktop"

REPO_WAVE="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs" 2>/dev/null || echo '?')"
FAILED=0

explorer_running="no"
if pgrep -x explorer-desktop >/dev/null 2>&1 || pgrep -f "Lertivaint Explorer" >/dev/null 2>&1; then
  explorer_running="yes"
fi

bundle_ver="?"
index_query="?"
if [[ -f "${APP}/Contents/Info.plist" ]]; then
  bundle_ver="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${APP}/Contents/Info.plist" 2>/dev/null || echo '?')"
fi
INDEX="${APP}/Contents/Resources/_up_/ui/index.html"
[[ -f "${INDEX}" ]] || INDEX="${APP}/Contents/Resources/ui/index.html"
if [[ -f "${INDEX}" ]]; then
  index_query="$(grep -Eo 'main\.js\?v=[^"]+' "${INDEX}" 2>/dev/null | head -1 | sed 's/main.js?v=//' || true)"
fi

echo "BEGIN_AGENT_INTEL_AR0_REPORT"
echo "=== mac-explorer-intel-ar0-reliability-baseline (${CONTRACT}) ==="
echo "generated_utc: $(date -u +%Y-%m-%dT%H:%MZ)"
echo "repo: ${ROOT}"
echo "app: ${APP}"
echo "explorer_running: ${explorer_running}"
echo "repo_wave: ${REPO_WAVE}"
echo "bundle_version: ${bundle_ver}"
echo "bundle_ui_query: ${index_query:-?}"
echo ""

# --- 1) Dalga / omnibox (runtime-probe özeti) ---
echo "--- 1) Sürüm ve dalga (Applications ↔ repo) ---"
probe_rc=0
probe_line=""
if [[ -x "${BIN}" ]]; then
  set +e
  probe_out="$(bash "${ROOT}/scripts/mac-explorer-runtime-probe.sh" "${APP}" 2>&1)"
  probe_rc=$?
  set -e
  probe_line="$(printf '%s\n' "${probe_out}" | grep -E '^(SONUÇ:|kaynak:|ikili:|  EKSIK|  OK  wave)' | head -n 12)"
  printf '%s\n' "${probe_line}"
else
  echo "HATA: ikili yok — ${BIN}"
  probe_rc=3
fi
wave_aligned="unknown"
if [[ -n "${REPO_WAVE}" && -n "${index_query}" && "${index_query}" == "${REPO_WAVE}" ]] && [[ "${probe_rc}" -eq 0 ]]; then
  wave_aligned="yes"
  echo "wave_ui_aligned: OK (${REPO_WAVE})"
elif [[ -n "${REPO_WAVE}" && -n "${index_query}" && "${index_query}" != "${REPO_WAVE}" ]]; then
  wave_aligned="no"
  echo "wave_ui_aligned: FAIL bundle main.js?v=${index_query} ≠ repo ${REPO_WAVE}"
else
  echo "wave_ui_aligned: REVIEW (probe_rc=${probe_rc})"
fi
echo ""

# --- 2) field-baseline ---
echo "--- 2) field-baseline ---"
baseline_rc=0
baseline_verdict="?"
set +e
baseline_out="$(bash "${ROOT}/scripts/mac-explorer-field-baseline.sh" "${APP}" 2>&1)"
baseline_rc=$?
set -e
baseline_verdict="$(printf '%s\n' "${baseline_out}" | grep '^verdict:' | tail -1 | sed 's/verdict: //' || echo '?')"
printf '%s\n' "${baseline_out}" | grep -E '^(verdict:|repo_wave:|bundle_index_query:|last_nav_wave:|last_nav_ok:|--- Gap ---)' || true
printf '%s\n' "${baseline_out}" | grep -E '^  [0-9]+\.' || true
echo "field_baseline_rc: ${baseline_rc}"
echo "field_baseline_verdict: ${baseline_verdict}"
if [[ "${baseline_verdict}" != "ALIGNED" ]]; then
  echo "öneri: bash scripts/mac-explorer-apply-local-build.sh && tekrar bu script"
fi
echo ""

# --- 3) SIGNOFF (sync — osr-input-diagnose bölüm 0 ile aynı mantık) ---
echo "--- 3) OSR tab signoff (SIGNOFF field_ready) ---"
signoff_ready="missing"
signoff_failures=""
active_id=""
committed_id=""
active_matches=""
if [[ -f "${SYNC_JSON}" ]]; then
  set +e
  signoff_block="$(node -e "
const fs=require('fs');
const p=process.argv[1];
const repoWave=process.argv[2]||'';
const j=JSON.parse(fs.readFileSync(p,'utf8'));
const wave=j.shell_fix_wave||'';
const ok=j.field_signoff_ready===true;
const amc=j.active_matches_committed===true;
const failures=(j.field_signoff_failures||[]).join(',');
const active=j.active_tab_id??'?';
const committed=j.committed_tab_id??'?';
console.log('active_tab_id:', active);
console.log('committed_tab_id:', committed);
console.log('active_matches_committed:', amc);
console.log('field_signoff_ready:', ok);
console.log('field_signoff_failures:', failures||'(yok)');
const hz='paint='+(j.paint_tick_hz_estimate??0).toFixed(1)+' live='+(j.live_frame_hz_estimate??0).toFixed(1);
if(repoWave && wave && wave!==repoWave){
  console.log('WARN: sync shell_fix_wave', wave, '≠ repo', repoWave);
}
console.log('SIGNOFF field_ready='+(ok?'PASS':'FAIL')+' '+hz);
process.exit(ok?0:3);
" "${SYNC_JSON}" "${REPO_WAVE}" 2>&1)"
  signoff_rc=$?
  set -e
  printf '%s\n' "${signoff_block}"
  signoff_ready="$(printf '%s\n' "${signoff_block}" | grep '^SIGNOFF field_ready=' | sed 's/.*field_ready=//' | cut -d' ' -f1)"
  active_id="$(printf '%s\n' "${signoff_block}" | grep '^active_tab_id:' | awk '{print $2}')"
  committed_id="$(printf '%s\n' "${signoff_block}" | grep '^committed_tab_id:' | awk '{print $2}')"
  active_matches="$(printf '%s\n' "${signoff_block}" | grep '^active_matches_committed:' | awk '{print $2}')"
  signoff_failures="$(printf '%s\n' "${signoff_block}" | grep '^field_signoff_failures:' | cut -d: -f2-)"
  if [[ "${signoff_rc}" -ne 0 ]]; then
    echo "not: Explorer'da aktif OSR sekmesine tıkla, iki sekme geç, tekrar çalıştır."
    echo "tam diag: bash scripts/mac-explorer-osr-input-diagnose.sh"
  fi
else
  echo "YOK: ${SYNC_JSON}"
  echo "SIGNOFF field_ready=SKIP (dosya yok — Explorer + OSR tıklama sonrası oluşur)"
fi
echo ""

# --- 4) Nav JSON ---
echo "--- 4) explorer-osr-last-nav.json ---"
nav_ok="missing"
nav_err=""
nav_deferred="no"
nav_fw="?"
if [[ -f "${NAV_JSON}" ]]; then
  if command -v jq >/dev/null 2>&1; then
    nav_ok="$(jq -r '.ok // "?"' "${NAV_JSON}" 2>/dev/null)"
    nav_err="$(jq -r '.err // empty' "${NAV_JSON}" 2>/dev/null)"
    nav_fw="$(jq -r '.frame_width // 0' "${NAV_JSON}" 2>/dev/null)"
    if [[ "${nav_err}" == "deferred-navigate-in-progress" ]] || grep -q 'deferred-navigate' "${NAV_JSON}" 2>/dev/null; then
      nav_deferred="yes"
    fi
    jq -c '{ok,err,shell_fix_wave,frame_width,frame_height,paint_backend}' "${NAV_JSON}" 2>/dev/null || cat "${NAV_JSON}"
  else
    grep -E '"ok"|"err"|deferred|shell_fix_wave|frame_width' "${NAV_JSON}" || cat "${NAV_JSON}"
    nav_ok="$(grep -Eo '"ok":\s*(true|false)' "${NAV_JSON}" | head -1 | grep -q true && echo true || echo false)"
    grep -q 'deferred-navigate' "${NAV_JSON}" 2>/dev/null && nav_deferred="yes"
  fi
  echo "nav_summary: ok=${nav_ok} deferred=${nav_deferred} err=${nav_err:-none} frame_width=${nav_fw}"
  if [[ "${nav_ok}" == "false" && "${nav_err}" == *"renderer exited"* && -f "${SUPPORT}/cpf1-cold-boot-last.json" ]]; then
    echo "not_cold_boot: G4 bundled cold-boot CLI son canlı nav'ı sıfırlar — Explorer'da omnibox → https://example.com/ (web OSR), sayfa yüklensin, canvas tıkla, AR-0 tekrar."
  fi
else
  echo "YOK: ${NAV_JSON}"
fi
echo ""

# --- 5) phase-next + G1–G6 ---
echo "--- 5) Intel phase-next (stamp listesi) ---"
set +e
phase_out="$(bash "${ROOT}/scripts/mac-explorer-intel-phase-next.sh" --list 2>&1)"
phase_rc=$?
set -e
printf '%s\n' "${phase_out}" | grep -E '^(===|repo_wave:|  madde|  faz|sıradaki:|verdict:)' || printf '%s\n' "${phase_out}"
echo ""

echo "--- 6) G1–G6 mimari güvenilirlik (bu tur) ---"
g1="SKIP"
g2="SKIP"
g3="SKIP"
g4="SKIP"
g5="SKIP"
g6="SKIP"

if [[ "${signoff_ready}" == "PASS" && "${active_matches}" == "true" ]]; then
  g1="PASS"
elif [[ "${signoff_ready}" == "FAIL" ]]; then
  g1="FAIL"
elif [[ "${signoff_ready}" == "missing" || "${signoff_ready}" == "SKIP" ]]; then
  g1="SKIP"
else
  g1="FAIL"
fi

if [[ "${nav_ok}" == "true" && "${nav_deferred}" == "no" ]]; then
  if [[ "${nav_fw}" != "?" && "${nav_fw}" != "0" && "${nav_fw}" != "null" ]]; then
    g2="PASS"
  elif [[ -f "${NAV_JSON}" ]]; then
    g2="FAIL"
  fi
elif [[ "${nav_ok}" == "missing" ]]; then
  g2="SKIP"
else
  g2="FAIL"
fi

if [[ -n "${nav_err}" ]]; then
  if [[ "${nav_err}" == *"renderer exited"* ]] || [[ "${nav_err}" == *"navigation_committed"* ]]; then
    g3="FAIL"
  else
    g3="REVIEW"
  fi
elif [[ -f "${NAV_JSON}" && "${nav_ok}" == "true" ]]; then
  g3="REVIEW"
else
  g3="SKIP"
fi
g3_note="7 günlük renderer-exit sayımı bu scriptte yok — günlük kullanım notu"

COLD_JSON="${SUPPORT}/cpf1-cold-boot-last.json"
g4="SKIP"
g4_note="Soğuk açılış: LERTIVAINT_COLD_BOOT_TRIES=10 bash scripts/mac-explorer-cold-boot-bundled-smoke.sh"
if [[ -f "${COLD_JSON}" ]] && command -v jq >/dev/null 2>&1; then
  if jq -e '
    .contract == "cpf1-motor-cold-boot-v1" and .ok == true and
    ((.passes | tonumber) == (.tries | tonumber)) and (.tries | tonumber) >= 10
  ' "${COLD_JSON}" >/dev/null 2>&1; then
    g4="PASS"
    g4_note="cpf1-cold-boot-last.json: $(jq -r '[(.passes|tostring), (.tries|tostring)] | join("/")' "${COLD_JSON}") tries"
  elif jq -e '
    .contract == "cpf1-motor-cold-boot-v1" and .ok == true and
    ((.passes | tonumber) == (.tries | tonumber)) and (.tries | tonumber) >= 1
  ' "${COLD_JSON}" >/dev/null 2>&1; then
    g4="REVIEW"
    g4_note="hedef 10 tur: LERTIVAINT_COLD_BOOT_TRIES=10 bash scripts/mac-explorer-cold-boot-bundled-smoke.sh"
  elif jq -e '.contract == "cpf1-motor-cold-boot-v1"' "${COLD_JSON}" >/dev/null 2>&1; then
    g4="FAIL"
  fi
fi

HELPER_JSON="${SUPPORT}/cpf5-cef-helper-smoke-last.json"
if [[ -f "${HELPER_JSON}" ]] && command -v jq >/dev/null 2>&1; then
  if jq -e '
    (.ok == true) or (
      .contract == "cpf5-sandbox-r2-cef-field-v1" and
      (.helper_spawn.timed_out | not) and
      (.helper_path | type == "string" and length > 0)
    )
  ' "${HELPER_JSON}" >/dev/null 2>&1; then
    g5="PASS"
  else
    g5="FAIL"
  fi
else
  g5="SKIP"
  g5_note="bash scripts/mac-explorer-cpf5-cef-helper-smoke.sh"
fi

ship_stamps=0
[[ -f "${SUPPORT}/mac-osr-tab-sync-signoff.ok" ]] && ship_stamps=$((ship_stamps + 1))
[[ -f "${SUPPORT}/mac-osr-three-layer-program-signoff.ok" ]] && ship_stamps=$((ship_stamps + 1))
[[ -f "${SUPPORT}/shell-daily-smoke.ok" ]] && ship_stamps=$((ship_stamps + 1))
[[ -f "${SUPPORT}/mac-faz9-intel-daily-ship-gate-field.ok" ]] && ship_stamps=$((ship_stamps + 1))
if [[ "${ship_stamps}" -ge 3 ]]; then
  g6="REVIEW"
else
  g6="SKIP"
fi
g6_note="Tam G6: bash scripts/cpf0-ship-lock-verify.sh \"${APP}\""

for row in "G1_sekme_sync:${g1}" "G2_nav_ok:${g2}" "G3_renderer_7d:${g3}" "G4_cold_boot:${g4}" "G5_helper_smoke:${g5}" "G6_ship_lock:${g6}"; do
  echo "  ${row}"
done
echo "  G3_not: ${g3_note}"
echo "  G4_not: ${g4_note}"
[[ -n "${g5_note:-}" ]] && echo "  G5_not: ${g5_note}"
echo "  G6_not: ${g6_note}"
echo "  wave_aligned: ${wave_aligned}"
echo "  field_baseline: ${baseline_verdict}"
echo ""

overall="PARTIAL"
if [[ "${g1}" == "PASS" && "${g2}" == "PASS" && "${baseline_verdict}" == "ALIGNED" && "${wave_aligned}" == "yes" ]]; then
  overall="AR0_CORE_OK"
elif [[ "${g1}" == "FAIL" || "${g2}" == "FAIL" || "${baseline_verdict}" == "NEED_APPLY_LOCAL_BUILD" ]]; then
  overall="AR0_NEEDS_WORK"
  FAILED=1
else
  overall="AR0_INCOMPLETE_DATA"
  FAILED=2
fi
echo "overall: ${overall}"
echo "END_AGENT_INTEL_AR0_REPORT"

mkdir -p "${SUPPORT}"
export RECORD CONTRACT APP REPO_WAVE OVERALL="${overall}" G1="${g1}" G2="${g2}" G3="${g3}" G4="${g4}" G5="${g5}" G6="${g6}"
export BASELINE_VERDICT="${baseline_verdict}" WAVE_ALIGNED="${wave_aligned}" SIGNOFF="${signoff_ready}"
node -e "
const fs=require('fs');
const path=process.env.RECORD;
fs.writeFileSync(path, JSON.stringify({
  contract: process.env.CONTRACT,
  signed_at: new Date().toISOString(),
  app_path: process.env.APP,
  repo_wave: process.env.REPO_WAVE,
  overall: process.env.OVERALL,
  wave_aligned: process.env.WAVE_ALIGNED,
  field_baseline_verdict: process.env.BASELINE_VERDICT,
  signoff_field_ready: process.env.SIGNOFF,
  gates: { G1: process.env.G1, G2: process.env.G2, G3: process.env.G3, G4: process.env.G4, G5: process.env.G5, G6: process.env.G6 },
}, null, 2));
console.log('wrote', path);
"

exit "${FAILED}"