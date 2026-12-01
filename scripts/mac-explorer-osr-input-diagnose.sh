#!/usr/bin/env bash
# OSR tıklama / klavye — terminal kök neden (shim sembolü, son input diag, IPC smoke).
# Kullanım: Explorer açık → Google’da bir kez tıkla → bash scripts/mac-explorer-osr-input-diagnose.sh [APP]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

REPO_WAVE="$(node "${ROOT}/scripts/read-shell-ui-cache-query.mjs")"

echo "=== mac-explorer-osr-input-diagnose ==="
echo "app: ${APP}"
echo "repo wave: ${REPO_WAVE}"
node "${ROOT}/scripts/verify-mac-osr-runtime-probe.mjs"
node "${ROOT}/scripts/verify-mac-osr-three-layer-program-signoff.mjs"
echo ""

SUPPORT="${HOME}/Library/Application Support/lertivaint"
INPUT_JSON="${SUPPORT}/explorer-osr-last-input.json"
NAV_JSON="${SUPPORT}/explorer-osr-last-nav.json"
SYNC_JSON="${SUPPORT}/explorer-osr-tab-sync.json"

echo "--- 0) osr_tab_sync (tek satır: active / shm / input) ---"
if [[ -f "${SYNC_JSON}" ]]; then
  grep -E '"osr_tab_sync_line"|field_signoff_ready|field_signoff_failures|paint_tick_hz_estimate|live_frame_hz_estimate|active_matches_committed|shm_matches_committed' "${SYNC_JSON}" || cat "${SYNC_JSON}"
  echo ""
  node -e "
const fs=require('fs');
const p=process.argv[1];
const repoWave=process.argv[2]||'';
const j=JSON.parse(fs.readFileSync(p,'utf8'));
const wave=j.shell_fix_wave||'';
const ok=j.field_signoff_ready===true;
const hz='paint='+(j.paint_tick_hz_estimate??0).toFixed(1)+' live='+(j.live_frame_hz_estimate??0).toFixed(1);
if(repoWave && wave && wave!==repoWave){
  console.log('WARN: sync dalgası repo ile farklı ('+wave+' vs '+repoWave+') — apply-local-build');
}
console.log('SIGNOFF field_ready='+(ok?'PASS':'FAIL')+' '+hz+' failures='+(j.field_signoff_failures||[]).join(','));
if(!ok){ process.exitCode=3; }
" "${SYNC_JSON}" "${REPO_WAVE}" || echo "  → Tab/sekme/shm/input uyumsuz; taze build ve aktif sekmede OSR tık."
else
  echo "YOK: ${SYNC_JSON}"
  echo "  → Geliştirici paneli veya OSR tıklaması sonrası oluşur (dalga 0.0.160-fix-mac-osr+)."
fi
echo ""

echo "--- 1) son osr_input (UI tıklaması sonrası) ---"
if [[ -f "${INPUT_JSON}" ]]; then
  cat "${INPUT_JSON}"
else
  echo "YOK: ${INPUT_JSON}"
  echo "  → Explorer’da OSR görüntüsüne bir kez tıklayın; dosya oluşmazsa UI dalgası eski (main.js?v=0.0.33-osr-input-diag+)."
fi
echo ""

echo "--- 2) son navigate / paint ---"
if [[ -f "${NAV_JSON}" ]]; then
  grep -E '"ok"|paint_backend|osr_full_shm_path|shell_fix_wave|err"' "${NAV_JSON}" || cat "${NAV_JSON}"
else
  echo "YOK: ${NAV_JSON}"
fi
echo ""

STAGE=""
if [[ -d "${APP}/Contents/Resources/macos-beta-cef-resources" ]]; then
  STAGE="${APP}/Contents/Resources/macos-beta-cef-resources"
elif [[ -d "${APP}/../Resources/macos-beta-cef-resources" ]]; then
  STAGE="$(cd "${APP}/.." && pwd)/Resources/macos-beta-cef-resources"
fi

echo "--- 3) shim: lertiva_cef_osr_send_input sembolü ---"
SHIM=""
if [[ -n "${STAGE}" ]]; then
  for candidate in \
    "${STAGE}/lib/liblertiva_cef_osr.dylib" \
    "${STAGE}/bin/liblertiva_cef_osr.dylib" \
    "${STAGE}/Frameworks/liblertiva_cef_osr.dylib"; do
    if [[ -f "${candidate}" ]]; then
      SHIM="${candidate}"
      break
    fi
  done
fi
if [[ -z "${SHIM}" ]]; then
  echo "HATA: liblertiva_cef_osr.dylib bulunamadı — CEF stage yok veya eski paket."
  echo "  → bash scripts/mac-vitrin-publish-cef-auto.sh"
else
  echo "shim: ${SHIM}"
  if nm -gU "${SHIM}" 2>/dev/null | grep -q 'lertiva_cef_osr_send_input'; then
    echo "OK: lertiva_cef_osr_send_input export mevcut"
  else
    echo "HATA: send_input YOK — shim OSR boyar ama tıklama stub kalır."
    echo "  → node scripts/build-cef-osr-shim.mjs && bash scripts/mac-r3-cef-pipeline.sh"
  fi
fi
echo ""

echo "--- 4) kurulu dalga (strings) ---"
BIN="${APP}/Contents/MacOS/explorer-desktop"
if [[ -f "${BIN}" && -n "${REPO_WAVE}" ]]; then
  WAVE_STR_TMP="$(mktemp)"
  strings "${BIN}" >"${WAVE_STR_TMP}" 2>/dev/null || true
  if grep -Fq "${REPO_WAVE}" "${WAVE_STR_TMP}"; then
    echo "OK: kurulu ikili wave=${REPO_WAVE}"
    grep -F "${REPO_WAVE}" "${WAVE_STR_TMP}" | head -3
  else
    echo "wave string bulunamadı (beklenen: ${REPO_WAVE})"
  fi
  rm -f "${WAVE_STR_TMP}"
else
  echo "skip: explorer-desktop yok veya repo wave okunamadı"
fi
echo ""

echo "--- 5) IPC: navigate + pointer_down (CEF subprocess) ---"
if [[ -x "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" ]] && [[ -n "${STAGE}" ]]; then
  export LERTIVAINT_MACOS_CEF_STAGE_DIR="${STAGE}"
  export LERTIVAINT_CEF_SHIM_PATH="${SHIM}"
  URL="${SMOKE_URL:-https://www.google.com/}"
  export LERTIVAINT_CEF_USER_DATA="${TMPDIR:-/tmp}/lertivaint-osr-input-diag-$$"
  rm -rf "${LERTIVAINT_CEF_USER_DATA}"
  mkdir -p "${LERTIVAINT_CEF_USER_DATA}"
  if pgrep -x explorer-desktop >/dev/null 2>&1 || pgrep -f "Lertivaint Explorer" >/dev/null 2>&1; then
    echo "not: Explorer açık — adım 5 paylaşılan …/cef yerine izole profil kullanır (${LERTIVAINT_CEF_USER_DATA})."
  fi
  LAUNCHER="${STAGE}/bin/explorer-renderer"
  REAL_BIN="${STAGE}/bin/explorer-renderer-bin"
  RENDERER_BIN="${REAL_BIN}"
  if [[ -x "${LAUNCHER}" ]]; then
  RENDERER_BIN="${LAUNCHER}"
  fi
  NAV_LINE="$(node -e "console.log(JSON.stringify({version:1,from:'browser',payload:{type:'navigate',tab_id:1,url:process.argv[1]}}))" "${URL}")"
  INPUT_LINE='{"version":1,"from":"browser","payload":{"type":"osr_input","tab_id":1,"kind":"pointer_down","x_permille":500,"y_permille":350,"key":null}}'
  set +e
  IPC_OUT="$(
    export RENDERER_BIN NAV_LINE INPUT_LINE
    env LERTIVAINT_PAINT_BACKEND=cef-embed LERTIVAINT_OSR_SHM=1 LERTIVAINT_PRODUCTION_RENDERER=1 node <<'NODE'
const { spawn } = require("child_process");
const bin = process.env.RENDERER_BIN;
const cwd = process.env.LERTIVAINT_MACOS_CEF_STAGE_DIR;
const child = spawn(bin, [], {
  env: process.env,
  cwd,
  stdio: ["pipe", "pipe", "pipe"],
});
let out = "";
let err = "";
child.stdout.on("data", (c) => { out += c; });
child.stderr.on("data", (c) => { err += c; });
child.stdin.write(process.env.NAV_LINE + "\n");
child.stdin.write(process.env.INPUT_LINE + "\n");
child.stdin.end();
const timer = setTimeout(() => child.kill("SIGTERM"), 120000);
child.on("close", () => {
  clearTimeout(timer);
  process.stdout.write(out);
  if (err.trim()) {
    process.stdout.write("--- stderr ---\n");
    process.stdout.write(err);
  }
  const ack = /"accepted"\s*:\s*true/.test(out) && /input_ack|InputAck|"type"\s*:\s*"input_ack"/.test(out);
  process.exit(ack ? 0 : 2);
});
NODE
  )"
  IPC_RC=$?
  set -e
  if [[ "${IPC_RC}" -eq 0 ]]; then
    echo "OK: navigation + osr_input → input_ack accepted:true"
    echo "${IPC_OUT}" | tail -n 6
  else
    echo "HATA: input_ack accepted:false veya yanıt yok (rc=${IPC_RC})"
    echo "${IPC_OUT}" | tail -n 40
  fi
else
  echo "atlandı (stage veya smoke script yok)"
fi
echo ""

echo "--- özet (kök neden) ---"
if [[ -f "${INPUT_JSON}" ]]; then
  if grep -q '"accepted": false' "${INPUT_JSON}" 2>/dev/null; then
    echo "• Son tıklama reddedildi — reject_reason alanına bakın (çoğunlukla shim_reject: veya MissingShim send_input)."
  elif grep -q '"accepted": true' "${INPUT_JSON}" 2>/dev/null; then
    echo "• IPC kabul ediyor; sayfa tepki vermiyorsa CEF koordinat/zoom veya eski canvas katmanı (z-index fix dalgası) deneyin."
  fi
fi
if [[ -n "${SHIM}" ]] && ! nm -gU "${SHIM}" 2>/dev/null | grep -q 'lertiva_cef_osr_send_input'; then
  echo "• Kesin: gömülü shim tıklama API’si içermiyor — yeniden CEF pipeline şart."
fi