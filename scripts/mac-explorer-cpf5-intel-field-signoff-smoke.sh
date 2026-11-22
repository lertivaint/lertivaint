#!/usr/bin/env bash
# CPF-5 Intel daily driver — sandbox program zinciri + Mac güvenlik yüzeyi (R-1 field).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"

echo "=== mac-explorer-cpf5-intel-field-signoff-smoke ==="
echo "contract: cpf5r7-signoff-v1 + cpf5-sandbox-v1 + cpf5-sandbox-baseline-v1"

node "${ROOT}/scripts/verify-cpf5-sandbox-r0-baseline.mjs"
node "${ROOT}/scripts/verify-cpf5-sandbox-r2-cef-helper-field.mjs"
node "${ROOT}/scripts/verify-cpf5-sandbox-r3-site-isolation-field.mjs"
node "${ROOT}/scripts/verify-cpf5-sandbox-r4-security-panel-field.mjs"
node "${ROOT}/scripts/verify-cpf5-sandbox-r5-seatbelt-field.mjs"
node "${ROOT}/scripts/verify-cpf5-sandbox-security.mjs"
node "${ROOT}/scripts/verify-cpf5r0-sandbox-platform.mjs"
node "${ROOT}/scripts/verify-cpf5r1-macos-sandbox.mjs"
node "${ROOT}/scripts/verify-cpf5r2-windows-sandbox.mjs"
node "${ROOT}/scripts/verify-cpf5r3-security-panel.mjs"
node "${ROOT}/scripts/verify-cpf5r4-sdl-release.mjs"
node "${ROOT}/scripts/verify-cpf5r7-program-signoff.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: Mac golden (not macOS)"
  exit 0
fi

if [[ ! -d "${APP}" ]]; then
  echo "HATA: missing app ${APP}"
  exit 2
fi

bash "${ROOT}/scripts/mac-explorer-shell-daily-driver-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf5-cef-helper-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf5-site-isolation-smoke.sh" "${APP}"
bash "${ROOT}/scripts/mac-explorer-cpf5-security-panel-field-smoke.sh"
bash "${ROOT}/scripts/mac-explorer-cpf5-seatbelt-field-smoke.sh" "${APP}"

echo "operatör: Ayarlar → Güvenlik — CEF helper, sandbox özeti, mixed content satırları"
echo "operatör: cpf5-cef-helper-smoke-last.json — R2 helper spawn kaydı"
echo "operatör: cpf5-site-isolation-smoke-last.json — R3 iki origin multi-tab"
echo "operatör: iki origin sekmesi açıkken shell_export_sandbox_parity_status_json → active_site_slots"
echo "OK: CPF-5 Intel field signoff (repo + daily golden)"