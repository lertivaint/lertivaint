#!/usr/bin/env bash
# CPF-3 Intel / Mac saha %100 — operatör signoff (matrix + fluidity repo + isteğe bağlı smokes).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${1:-$DEFAULT_APP}"
if [[ "${APP}" != *".app"* ]] || [[ "${APP}" == \#* ]]; then
  APP="${DEFAULT_APP}"
fi

CONTRACT="cpf3-fluidity-field-100-signoff-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"
STATUS_FILE="${RECORD_DIR}/cpf3-fluidity-status-last.json"
RECORD_FILE="${RECORD_DIR}/cpf3-fluidity-field-100-signoff-last.json"

echo "=== mac-explorer-cpf3-field-100-signoff ==="
echo "contract: ${CONTRACT}"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -f "${STATUS_FILE}" ]]; then
  set +e
  FIELD_RC="$(
    python3 - <<'PY'
import json, os, sys
path = os.path.expanduser("~/Library/Application Support/lertivaint/cpf3-fluidity-status-last.json")
with open(path) as f:
    d = json.load(f)
live = int(d.get("live_frame_sample_count") or 0)
fused = float(d.get("fused_hz_estimate") or 0)
intel_min = float(d.get("intel_min_hz") or 12)
if live < 2 or fused < intel_min:
    felt = d.get("felt_fluidity_estimate_percent")
    print(
        f"HATA: saha Hz yetersiz (live_frame_sample_count={live}, fused_hz_estimate={fused}, "
        f"felt={felt}, hedef fused>={intel_min}).\n"
        "  1) example.com — Hub kapalı — 30 sn scroll\n"
        "  2) ⌥⌘F → Akıcılık (Baseline değil); panelde yazılan live/fused satırına bakın\n"
        "  3) python3 ile dosyayı doğrulayın; Hub Yenile veya headless export saha dosyasını sıfırlar\n"
        "  4) Bu scripti tekrar çalıştırın",
        file=sys.stderr,
    )
    sys.exit(2)
print(f"OK: saha özeti live_samples={live} fused_hz={fused}")
PY
  )"
  PYC=$?
  set -e
  if [[ "${PYC}" -ne 0 ]]; then
    echo "${FIELD_RC}" >&2
    exit "${PYC}"
  fi
  echo "${FIELD_RC}"
elif [[ "$(uname -s)" == "Darwin" ]]; then
  echo "HATA: ${STATUS_FILE} yok — Explorer → scroll → Hub Akıcılık, sonra tekrar deneyin." >&2
  exit 2
fi

node "${ROOT}/scripts/verify-cpf3-field-100-signoff.mjs"

if [[ "$(uname -s)" == "Darwin" ]] && [[ -d "${APP}" ]]; then
  bash "${ROOT}/scripts/mac-explorer-osr-parity-matrix.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-osr-fluidity-hz-jank-smoke.sh" "${APP}" || true
  bash "${ROOT}/scripts/mac-explorer-quick-strings.sh" "${APP}" || true
fi

mkdir -p "${RECORD_DIR}"
node -e "
  const fs = require('fs');
  const fixture = JSON.parse(fs.readFileSync(process.argv[1], 'utf8'));
  const statusPath = process.argv[2];
  const recordPath = process.argv[3];
  const contract = process.argv[4];
  const appPath = process.argv[5];
  let status = {};
  if (fs.existsSync(statusPath)) {
    try { status = JSON.parse(fs.readFileSync(statusPath, 'utf8')); } catch {}
  }
  const record = {
    contract,
    signed_at: new Date().toISOString(),
    app_path: appPath,
    targets: {
      intel_hz_min_percent: fixture.intel_hz_min_percent,
      scroll_jank_min_percent: fixture.scroll_jank_min_percent,
      arm64_present_min_percent: fixture.arm64_present_min_percent,
      felt_fluidity_min_percent: fixture.felt_fluidity_min_percent,
    },
    status_excerpt: {
      intel_hz_percent: status.intel_hz_percent ?? null,
      scroll_jank_percent: status.scroll_jank_percent ?? null,
      arm64_present_percent: status.arm64_present_percent ?? null,
    },
    cursor_operator_matrix: fixture.cursor_operator_matrix_required,
  };
  fs.writeFileSync(recordPath, JSON.stringify(record, null, 2));
  console.log('wrote', recordPath);
" \
  "${ROOT}/testdata/osr/cpf3-fluidity-field-100-signoff-fixture.json" \
  "${STATUS_FILE}" \
  "${RECORD_FILE}" \
  "${CONTRACT}" \
  "${APP}"

echo "OK: ${CONTRACT}"