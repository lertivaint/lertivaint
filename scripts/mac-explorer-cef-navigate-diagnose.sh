#!/usr/bin/env bash
# Bundled CEF navigate kırılması: tam stderr, alt süreç izleme, CrashReporter, CEF debug.log.
# Kullanım: bash scripts/mac-explorer-cef-navigate-diagnose.sh ["/Applications/Lertivaint Explorer.app"]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
URL="${2:-https://example.com/}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

RES="${APP}/Contents/Resources/macos-beta-cef-resources"
DIAG_DIR="${LERTIVAINT_CEF_DIAG_DIR:-${TMPDIR:-/tmp}/lertivaint-cef-diagnose-$$}"
mkdir -p "${DIAG_DIR}"
CEF_LOG="${DIAG_DIR}/cef-chromium-debug.log"
PROC_LOG="${DIAG_DIR}/child-processes.log"
SMOKE_LOG="${DIAG_DIR}/smoke-full.log"
SUMMARY="${DIAG_DIR}/summary.txt"

echo "=== mac-explorer-cef-navigate-diagnose ==="
echo "app: ${APP}"
echo "stage: ${RES}"
echo "diag_dir: ${DIAG_DIR}"
echo "url: ${URL}"
echo ""

if [[ ! -d "${RES}" ]]; then
  echo "HATA: CEF stage yok — önce mac-vitrin-publish-cef-auto"
  exit 1
fi

SHIM="${RES}/lib/liblertiva_cef_osr.dylib"
echo "--- shim strings (cef markers) ---" | tee -a "${SUMMARY}"
if [[ -f "${SHIM}" ]]; then
  strings "${SHIM}" 2>/dev/null | grep -E 'navigate url=|create_browser|browser_created|derived LERTIVAINT_CEF_ROOT|cef_initialize ok' \
    | head -20 | tee -a "${SUMMARY}" || echo "(shim marker yok — eski build?)" | tee -a "${SUMMARY}"
else
  echo "HATA: shim yok: ${SHIM}" | tee -a "${SUMMARY}"
fi
echo "" | tee -a "${SUMMARY}"

echo "--- env özeti ---" | tee -a "${SUMMARY}"
{
  echo "sw_vers: $(sw_vers -productVersion) ($(uname -m))"
  echo "LERTIVAINT_CEF_DIAGNOSE=1"
  echo "LERTIVAINT_CEF_LOG=${CEF_LOG}"
} | tee -a "${SUMMARY}"

export LERTIVAINT_CEF_DIAGNOSE=1
export LERTIVAINT_CEF_LOG="${CEF_LOG}"
export LERTIVAINT_BUNDLED_RENDERER_SMOKE_TIMEOUT="${LERTIVAINT_BUNDLED_RENDERER_SMOKE_TIMEOUT:-120}"

monitor_children() {
  while [[ -f "${DIAG_DIR}/.monitor" ]]; do
    {
      date -u "+%Y-%m-%dT%H:%M:%SZ"
      ps aux 2>/dev/null | grep -E 'Lertivaint Explorer Renderer|cef_subprocess|Chromium Embedded' | grep -v grep || true
    } >>"${PROC_LOG}"
    sleep 0.2
  done
}

touch "${DIAG_DIR}/.monitor"
monitor_children &
MON_PID=$!

echo "--- smoke (CEF navigate, timeout ${LERTIVAINT_BUNDLED_RENDERER_SMOKE_TIMEOUT}s) ---"
set +e
bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "${URL}" 2>&1 | tee "${SMOKE_LOG}"
SMOKE_RC=${PIPESTATUS[0]}
set -e

rm -f "${DIAG_DIR}/.monitor"
wait "${MON_PID}" 2>/dev/null || true

echo "" | tee -a "${SUMMARY}"
echo "--- smoke rc=${SMOKE_RC} ---" | tee -a "${SUMMARY}"

classify() {
  local log="$1"
  if grep -q 'OK: navigation_committed (cef-embed osr)' "${log}"; then
    echo "SONUÇ: navigation_committed OK"
    return 0
  fi
  if grep -q 'OK: mock navigation_committed' "${log}"; then
    : # mock başarısı CEF sonucu değil
  fi
  if grep -q 'create_browser_sync failed\|create_browser failed\|create_browser queued=0' "${log}"; then
    echo "SONUÇ: browser oluşturulamadı (create_browser*)"
  elif grep -q 'browser_created timeout' "${log}"; then
    echo "SONUÇ: browser_created timeout (alt süreç/helper)"
  elif grep -q 'OnPaint timeout' "${log}"; then
    echo "SONUÇ: OnPaint timeout (ağ/GPU veya mesaj döngüsü)"
  elif grep -q 'cef_initialize failed' "${log}"; then
    echo "SONUÇ: cef_initialize failed"
  elif grep -q 'navigation_committed' "${log}" && ! grep -q 'OK: mock navigation_committed' "${log}"; then
    echo "SONUÇ: navigation_committed var ama paint_backend hatalı"
  elif grep -q 'on_paint deliver' "${log}" && ! grep -q 'OnPaint timeout' "${log}"; then
    echo "SONUÇ: OSR frame alındı ama IPC navigation_committed yok (Rust/encode?)"
  elif grep -q 'explorer-renderer:' "${log}"; then
    echo "SONUÇ: Rust renderer hatası (IPC öncesi)"
  elif grep -q 'navigate url=' "${log}" && ! grep -q 'browser_created ok' "${log}"; then
    echo "SONUÇ: navigate başladı, browser_created tamamlanmadı (muhtemel crash/abort)"
  else
    echo "SONUÇ: bilinmeyen — tam log: ${log}"
  fi
  return 1
}

classify "${SMOKE_LOG}" | tee -a "${SUMMARY}" || true

echo "" | tee -a "${SUMMARY}"
echo "--- stderr satırları (lertiva_cef_osr) ---" | tee -a "${SUMMARY}"
grep '\[lertiva_cef_osr\]' "${SMOKE_LOG}" 2>/dev/null | tee -a "${SUMMARY}" || echo "(yok)" | tee -a "${SUMMARY}"

echo "" | tee -a "${SUMMARY}"
echo "--- son CrashReporter (Explorer / Helper) ---" | tee -a "${SUMMARY}"
CRASH_DIR="${HOME}/Library/Logs/DiagnosticReports"
if [[ -d "${CRASH_DIR}" ]]; then
  ls -lt "${CRASH_DIR}" 2>/dev/null | grep -iE 'Lertivaint|Explorer Renderer|cef_subprocess|Chromium' | head -8 | tee -a "${SUMMARY}" || \
    echo "(son 2 saatte eşleşen crash yok)" | tee -a "${SUMMARY}"
  LATEST="$(ls -t "${CRASH_DIR}"/* 2>/dev/null | head -1 || true)"
  if [[ -n "${LATEST}" ]]; then
    echo "en yeni rapor: ${LATEST}" | tee -a "${SUMMARY}"
    head -40 "${LATEST}" >>"${DIAG_DIR}/latest-crash-head.txt" 2>/dev/null || true
    echo "  özet: ${DIAG_DIR}/latest-crash-head.txt" | tee -a "${SUMMARY}"
  fi
else
  echo "(DiagnosticReports yok)" | tee -a "${SUMMARY}"
fi

echo "" | tee -a "${SUMMARY}"
if [[ -f "${CEF_LOG}" ]]; then
  echo "--- CEF debug.log (son 30 satır) ---" | tee -a "${SUMMARY}"
  tail -n 30 "${CEF_LOG}" | tee -a "${SUMMARY}"
else
  echo "CEF debug.log yok (${CEF_LOG}) — LERTIVAINT_CEF_DIAGNOSE shim build gerekir" | tee -a "${SUMMARY}"
fi

echo "" | tee -a "${SUMMARY}"
echo "tam çıktı: ${SMOKE_LOG}"
echo "alt süreç izleme: ${PROC_LOG}"
echo "özet: ${SUMMARY}"

if [[ "${SMOKE_RC}" -eq 0 ]]; then
  exit 0
fi
exit "${SMOKE_RC}"