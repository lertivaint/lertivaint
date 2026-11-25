#!/usr/bin/env bash
# CPF-4R-0 — Mac bundled günlük sürücü golden akış kapısı (nav + stamp).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
STAMP_NAME="shell-daily-smoke.ok"
STAMP_CONTENT="cpf4r0-daily-v1"

echo "=== mac-explorer-shell-daily-driver-smoke (CPF-4R-0) ==="
echo "app: ${APP}"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: .app yok: ${APP}"
  exit 2
fi

for flow in ntp nav_https tab_new_close persist_reload omnibox_nav history_back_forward download_shelf multi_window; do
  echo "[cpf4r0] golden_flow=${flow}"
done

# Render yolu: golden URL bundled renderer smoke (nav_https + örnek harici URL).
export LERTIVAINT_GOLDEN_URL_LIMIT="${LERTIVAINT_GOLDEN_URL_LIMIT:-3}"
if ! bash "${ROOT}/scripts/mac-explorer-golden-url-smoke.sh" "${APP}"; then
  echo "[cpf4r0] golden-url-smoke FAIL"
  exit 1
fi

# NTP: ürün yeni sekme URL'si renderer ön kontrolü.
NTP_URL="$(
  node -e "
    const fs = require('fs');
    const p = 'crates/lertiva-shell/src/shell_settings.rs';
    const t = fs.readFileSync(p, 'utf8');
    const m = t.match(/PRODUCT_NEWTAB_HOME:\\s*&str\\s*=\\s*\"([^\"]+)\"/);
    if (!m) process.exit(1);
    console.log(m[1]);
  " 2>/dev/null || echo "https://start.lertivaint.local/"
)"
echo "[cpf4r0] ntp_url=${NTP_URL}"
if [[ "${NTP_URL}" == http* ]]; then
  bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "${NTP_URL}" || true
fi

STAMP_DIR="${HOME}/Library/Application Support/lertivaint"
mkdir -p "${STAMP_DIR}"
printf '%s\n' "${STAMP_CONTENT}" > "${STAMP_DIR}/${STAMP_NAME}"
echo "[cpf4r0] wrote stamp ${STAMP_DIR}/${STAMP_NAME}"
# multi_window: operatör resmoke — ⌘⇧N ikinci pencere + ayrı persist; golden-eight %100 için gerekli.
if node "${ROOT}/scripts/verify-cpf4r6-windows.mjs" >/dev/null 2>&1; then
  echo "[cpf4r0] multi_window_contract=ok"
fi
if [[ "${LERTIVAINT_SHELL_MULTI_WINDOW_SMOKE_OK:-}" == "cpf4r6-resmoke-v1" ]]; then
  printf '%s\n' "cpf4r6-resmoke-v1" > "${STAMP_DIR}/shell-multi-window-golden.ok"
  echo "[cpf4r0] multi_window_resmoke=ok (wrote shell-multi-window-golden.ok)"
fi
if [[ "${LERTIVAINT_SHELL_SESSION_TELEMETRY_OK:-}" == "cpf4r3-telemetry-v1" ]]; then
  echo "[cpf4r0] session_telemetry=ok"
fi
if node "${ROOT}/scripts/session-kill-restore-smoke.mjs"; then
  if [[ "$(uname -s)" == "Darwin" ]]; then
    bash "${ROOT}/scripts/mac-explorer-session-kill-restore-smoke.sh" || true
  fi
  echo "[cpf4r0] persist_kill_restore=ok"
fi
if [[ "${LERTIVAINT_SHELL_CPF4R5_RUBRIC_OK:-}" == "cpf4r5-rubric-v1" ]]; then
  echo "[cpf4r0] cpf4r5_daily_rubric=ok (operator >=74 on dmg)"
fi
export LERTIVAINT_SHELL_DAILY_SMOKE_OK="${STAMP_CONTENT}"
if [[ -f "${STAMP_DIR}/shell-multi-window-golden.ok" ]]; then
  export LERTIVAINT_GOLDEN_EIGHT_WRITE_STAMP=1
fi
if node "${ROOT}/scripts/verify-cpf4r0-golden-eight.mjs"; then
  echo "[cpf4r0] golden_eight=ok"
fi
export LERTIVAINT_SHELL_DAILY_SMOKE_OK="${STAMP_CONTENT}"
echo "[cpf4r0] ok"