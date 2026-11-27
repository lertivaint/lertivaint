#!/usr/bin/env bash
# Tek rapor: siyah ekran / renderer / sandbox / arama programı / son JSON teşhisleri.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
SUPPORT="${HOME}/Library/Application Support/lertivaint"
REPORT="${2:-/tmp/lertivaint-explorer-health-$(date +%Y%m%d-%H%M%S).txt}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "macOS only"
  exit 0
fi

exec > >(tee "${REPORT}") 2>&1

echo "=== lertivaint explorer operator health ==="
echo "app: ${APP}"
echo "report: ${REPORT}"
echo "git: $(cd "${ROOT}" && git rev-parse --short HEAD 2>/dev/null || echo unknown)"
echo ""

echo "=== 1) black-screen triage ==="
bash "${ROOT}/scripts/mac-explorer-black-screen-triage.sh" "${APP}" || true
echo ""

echo "=== 2) search provider (repo) ==="
if [[ -f "${ROOT}/scripts/verify-search-provider-program.mjs" ]]; then
  (cd "${ROOT}" && node scripts/verify-search-provider-program.mjs) || true
else
  echo "skip: verify-search-provider-program.mjs yok — git pull main"
fi
echo ""

echo "=== 2b) UI / shell dal uyarısı (runtime-diag) ==="
RUNTIME="${SUPPORT}/explorer-runtime-diag-last.json"
if [[ -f "${RUNTIME}" ]]; then
  python3 - <<'PY' "${RUNTIME}" "${ROOT}"
import json, sys, subprocess
diag = json.load(open(sys.argv[1]))
root = sys.argv[2]
rt = diag.get("runtime") or {}
wave = rt.get("shell_fix_wave") or "?"
ui_q = rt.get("ui_main_cache_query") or "?"
head = subprocess.run(
    ["git", "-C", root, "rev-parse", "--short", "HEAD"],
    capture_output=True,
    text=True,
)
branch = subprocess.run(
    ["git", "-C", root, "rev-parse", "--abbrev-ref", "HEAD"],
    capture_output=True,
    text=True,
)
print(f"runtime shell_fix_wave: {wave}")
print(f"runtime ui_main_cache_query: {ui_q}")
print(f"repo HEAD: {head.stdout.strip() or '?'} ({branch.stdout.strip() or '?'})")
if "fix-settings-panel-exit" in (branch.stdout or "") and "fix-settings" not in ui_q:
    print("UYARI: Dal fix-settings ama uygulama UI eski — apply-local-build şart.")
PY
else
  echo "(explorer-runtime-diag-last.json yok — Explorer bir kez açılıp kapatılsın)"
fi
echo ""

echo "=== 3) diagnostic JSON (varsa) ==="
for f in \
  "${SUPPORT}/explorer-osr-last-nav.json" \
  "${SUPPORT}/explorer-runtime-diag-last.json" \
  "${SUPPORT}/cpf5-sandbox-status-last.json" \
  "${SUPPORT}/profiles/default/shell-state.json"; do
  echo "--- ${f} ---"
  if [[ -f "${f}" ]]; then
    python3 -m json.tool "${f}" 2>/dev/null || cat "${f}"
  else
    echo "(missing)"
  fi
  echo ""
done

echo "=== 4) önerilen sıra (siyah / tıklama / Bing) ==="
echo "1. Explorer ⌘Q (Activity Monitor: Renderer/Helper kalmadı)"
echo "2. LERTIVAINT_RESET_CEF=1 bash scripts/mac-explorer-reset-shell-state.sh"
echo "3. Ayarlar → Sistem/Motor → Üretim sandbox KAPALI → ⌘Q"
echo "4. git pull + bash scripts/mac-explorer-apply-local-build.sh"
echo "5. Bing test: önce https://example.com sonra arama"
echo "6. Bu raporu paylaş: ${REPORT}"
echo ""
echo "=== done ==="