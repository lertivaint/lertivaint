#!/usr/bin/env bash
# Parity faz sırası: prepare | run (sıra signoff) — holistic/close ayrı scriptlerde.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DEFAULT_APP="/Applications/Lertivaint Explorer.app"
APP="${APP:-$DEFAULT_APP}"
MODE="prepare"
THROUGH=9
CONTRACT="parity-faz-operator-sequence-v1"
RECORD_DIR="${HOME}/Library/Application Support/lertivaint"

usage() {
  cat <<'EOF'
usage: mac-explorer-parity-faz-operator.sh prepare [--through N]
       mac-explorer-parity-faz-operator.sh run [--through N] [/path/to.app]

  prepare — kontrol listesi + mevcut status dosyaları (signoff yok)
  run     — sıra 1..N için field signoff scriptleri (fazlar bittikten sonra close önerilir)

  holistic: scripts/mac-explorer-parity-holistic-test.sh
  close:    scripts/mac-explorer-parity-program-close.sh
EOF
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    prepare | run) MODE="$1"; shift ;;
    --through)
      THROUGH="${2:?}"
      shift 2
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *.app)
      APP="$1"
      shift
      ;;
    *)
      echo "bilinmeyen argüman: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

status_hint() {
  local file="$1"
  if [[ -f "${RECORD_DIR}/${file}" ]]; then
    echo "  [var] ${RECORD_DIR}/${file}"
  else
    echo "  [eksik] ${RECORD_DIR}/${file}"
  fi
}

print_prepare() {
  echo "=== mac-explorer-parity-faz-operator (${MODE}) ==="
  echo "contract: ${CONTRACT}  through: ${THROUGH}"
  echo ""
  echo "Ship: git pull origin main && bash scripts/mac-vitrin-publish-cef-auto.sh"
  echo ""
  if [[ "${THROUGH}" -ge 1 ]]; then
    echo "Sıra 1 — CPF-3 Akıcılık (cpf3-fluidity-saha-measure-v1)"
    echo "  example.com — Hub kapalı — 30 sn scroll → ⌥⌘F → Akıcılık"
    status_hint "cpf3-fluidity-status-last.json"
    echo ""
  fi
  if [[ "${THROUGH}" -ge 2 ]]; then
    echo "Sıra 2 — CPF-5 Sandbox (cpf5-sandbox-saha-export-v1)"
    echo "  Hub → Sandbox saha dışa aktar"
    status_hint "cpf5-sandbox-status-last.json"
    echo ""
  fi
  if [[ "${THROUGH}" -ge 3 ]]; then
    echo "Sıra 3 — CPF-6 Web uyumluluk"
    echo "  Explorer kapalı: bash scripts/mac-explorer-export-operator-parity-json.sh"
    echo "  (veya Hub Yenile / shell_export_web_compat_parity_status_json)"
    status_hint "cpf6-web-compat-status-last.json"
    echo ""
  fi
  if [[ "${THROUGH}" -ge 4 ]]; then
    echo "Sıra 4 — CPF-7 Uzantılar"
    echo "  Aynı headless export batch (cpf7-extensions-status-last.json)"
    status_hint "cpf7-extensions-status-last.json"
    echo ""
  fi
  if [[ "${THROUGH}" -ge 5 ]]; then
    echo "Sıra 5 — CPF-8 DevTools"
    echo "  Hub → DevTools saha dışa aktar"
    status_hint "cpf8-devtools-status-last.json"
    echo ""
  fi
  if [[ "${THROUGH}" -ge 6 ]]; then
    echo "Sıra 6 — CPF-9 Sync/PWA"
    echo "  Aynı headless export batch (cpf9-sync-status-last.json)"
    status_hint "cpf9-sync-status-last.json"
    echo ""
  fi
  if [[ "${THROUGH}" -ge 7 ]]; then
    echo "Sıra 7–9 — CPF-10…12 tüketici yüzey + Intel program"
    echo "  Ayarlar → Motor; ardından holistic + program-close"
    echo ""
  fi
  echo "Sonraki: bash scripts/mac-explorer-parity-holistic-test.sh"
  echo "Kapanış: bash scripts/mac-explorer-parity-program-close.sh \"${APP}\""
}

run_signoff() {
  local n="$1"
  case "${n}" in
    1) bash "${ROOT}/scripts/mac-explorer-cpf3-field-100-signoff.sh" "${APP}" ;;
    2) bash "${ROOT}/scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh" "${APP}" ;;
    3) bash "${ROOT}/scripts/mac-explorer-cpf6-web-compat-field-100-signoff.sh" "${APP}" ;;
    4) bash "${ROOT}/scripts/mac-explorer-cpf7-extensions-field-100-signoff.sh" "${APP}" ;;
    5) bash "${ROOT}/scripts/mac-explorer-cpf8-devtools-field-100-signoff.sh" "${APP}" ;;
    6) bash "${ROOT}/scripts/mac-explorer-cpf9-sync-field-100-signoff.sh" "${APP}" ;;
    *)
      echo "Sıra ${n}: signoff yok (CPF-10…12 — program-close)" >&2
      return 0
      ;;
  esac
}

if [[ "${MODE}" == "prepare" ]]; then
  print_prepare
  exit 0
fi

echo "=== mac-explorer-parity-faz-operator (run) ==="
echo "contract: ${CONTRACT}  through: ${THROUGH}  app: ${APP}"
echo "not: tüm fazlar hazır değilse close yerine yalnızca eksik sıraları tamamlayın."
echo ""

for ((n = 1; n <= THROUGH && n <= 6; n++)); do
  echo "--- sıra ${n} signoff ---"
  run_signoff "${n}"
  echo ""
done

if [[ "${THROUGH}" -le 2 ]]; then
  echo "OK: sıra 1–${THROUGH} signoff tamam (holistic test önerilir)"
else
  echo "OK: sıra 1–${THROUGH} signoff çalıştırıldı"
fi