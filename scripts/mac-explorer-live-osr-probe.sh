#!/usr/bin/env bash
# Smoke-benzeri terminal çıktısı + LVOS shm analizi (siyah kare / okuma hatası).
# Kullanım:
#   bash scripts/mac-explorer-live-osr-probe.sh [APP] [URL]
#   bash scripts/mac-explorer-live-osr-probe.sh   # example.com + google
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
ONLY_URL="${2:-}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

probe_shm_path() {
  local path="$1"
  node -e "
const fs = require('fs');
const p = process.argv[1];
try {
  const data = fs.readFileSync(p);
  if (data.length < 13) throw new Error('truncated');
  const magic = data.slice(0, 4).toString('ascii');
  if (magic !== 'LVOS') throw new Error('bad magic ' + magic);
  const w = data.readUInt32LE(5);
  const h = data.readUInt32LE(9);
  const bgra = data.slice(13);
  const pixels = w * h;
  const step = pixels > 40000 ? 16 : 1;
  let blank = 0, sampled = 0;
  for (let i = 0; i < pixels; i += step) {
    const s = i * 4;
    const b = bgra[s], g = bgra[s + 1], r = bgra[s + 2], a = bgra[s + 3];
    sampled++;
    if (a < 8 || (r < 12 && g < 12 && b < 12)) blank++;
  }
  const ratio = sampled ? blank / sampled : 1;
  console.log(JSON.stringify({ path: p, width: w, height: h, blank_ratio: ratio, bytes: bgra.length }));
  process.exit(ratio > 0.92 ? 2 : 0);
} catch (e) {
  console.log(JSON.stringify({ path: p, error: String(e.message || e), blank_ratio: 1 }));
  process.exit(1);
}
" "${path}"
}

run_one() {
  local url="$1"
  echo ""
  echo "=== live-osr-probe url=${url} ==="
  set +e
  OUT="$(bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "${url}" 2>&1)"
  RC=$?
  set -e
  echo "${OUT}" | tail -n 20
  local shm
  shm="$(printf '%s' "${OUT}" | grep -o '"osr_full_shm_path":"[^"]*"' | head -1 | sed 's/.*"osr_full_shm_path":"//;s/"$//')"
  if [[ -z "${shm}" ]]; then
    echo "PROBE: osr_full_shm_path yok (smoke rc=${RC})"
    if printf '%s' "${OUT}" | grep -q 'mach_port_rendezvous'; then
      echo "NOT: mach_port_rendezvous stderr — GPU helper; live kare dosya shm ile gelir (--in-process-gpu)."
      printf '%s' "${OUT}" | grep -E 'mach_port_rendezvous|shared_memory_switch' | tail -5 || true
    fi
    return "${RC}"
  fi
  echo "PROBE shm: ${shm}"
  set +e
  probe_shm_path "${shm}"
  PROBE_RC=$?
  set -e
  if [[ "${PROBE_RC}" -eq 2 ]]; then
    echo "UYARI: kare neredeyse tamamen siyah/boş (blank_ratio>0.92) — UI siyah kalır; paint_tick döngüsü gerekir"
  elif [[ "${PROBE_RC}" -ne 0 ]]; then
    echo "HATA: LVOS dosyası okunamadı"
  else
    echo "OK: LVOS okundu, içerik var"
  fi
  return "${RC}"
}

echo "İpucu: tam siyah ekran raporu → bash scripts/mac-explorer-black-viewport-report.sh"
echo "=== mac-explorer-live-osr-probe ==="
echo "app: ${APP}"

FAIL=0
if [[ -n "${ONLY_URL}" ]]; then
  run_one "${ONLY_URL}" || FAIL=1
else
  run_one "https://example.com/" || FAIL=1
  run_one "https://www.google.com/" || FAIL=1
fi

echo ""
echo "Canlı uygulama (Explorer bu Terminal'den):"
echo "  LERTIVAINT_EXPLORER_TRACE=1 bash scripts/mac-explorer-launch-trace.sh"
echo "Omnibox sonrası Inspector:"
echo "  await window.__TAURI__.core.invoke('shell_active_osr_shm_probe')"
echo "Tam teşhis:"
echo '  bash scripts/mac-explorer-cef-navigate-diagnose.sh "/Applications/Lertivaint Explorer.app"'

exit "${FAIL}"