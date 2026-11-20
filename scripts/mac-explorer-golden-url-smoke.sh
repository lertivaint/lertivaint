#!/usr/bin/env bash
# CPF-1 — golden URL bundled renderer smoke (example, google, vitrin).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
SMOKE="${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh"

if [[ ! -x "${SMOKE}" ]]; then
  echo "[golden-url-smoke] Eksik: ${SMOKE}"
  exit 2
fi

URLS=(
  "https://example.com/"
  "https://www.google.com/"
  "https://lertivault.xyz/"
)

echo "[golden-url-smoke] app=${APP}"
fail=0
for url in "${URLS[@]}"; do
  echo "[golden-url-smoke] --- ${url}"
  if ! bash "${SMOKE}" "${APP}" "${url}"; then
    echo "[golden-url-smoke] FAIL ${url}"
    fail=$((fail + 1))
  else
    echo "[golden-url-smoke] OK ${url}"
  fi
done

if [[ "${fail}" -gt 0 ]]; then
  echo "[golden-url-smoke] ${fail} URL başarısız"
  exit 1
fi
echo "[golden-url-smoke] tüm golden URL'ler geçti"