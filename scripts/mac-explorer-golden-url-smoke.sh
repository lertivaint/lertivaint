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

GOLDEN_JSON="${ROOT}/testdata/web-compat/cpf6-golden-live-urls.json"
if [[ -f "${GOLDEN_JSON}" ]]; then
  URLS=()
  # macOS varsayılan bash 3.2 — mapfile yok; while-read ile doldur.
  while IFS= read -r _url; do
    [[ -n "${_url}" ]] && URLS+=("${_url}")
  done < <(
    node -e "
      const u = JSON.parse(require('fs').readFileSync(process.argv[1], 'utf8')).urls;
      if (!Array.isArray(u) || !u.length) process.exit(1);
      u.forEach((x) => console.log(x));
    " "${GOLDEN_JSON}"
  )
  if [[ "${#URLS[@]}" -eq 0 ]]; then
    echo "[golden-url-smoke] HATA: fixture URL listesi boş"
    exit 1
  fi
else
  URLS=(
    "https://example.com/"
    "https://www.google.com/"
    "https://lertivault.xyz/"
  )
fi

echo "[golden-url-smoke] app=${APP}"
# shellcheck source=scripts/mac-explorer-smoke-preflight.sh
source "${ROOT}/scripts/mac-explorer-smoke-preflight.sh"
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
# Smoke her URL için ayrı renderer/helper başlatır; GUI açılmadan önce kaldır.
echo "[golden-url-smoke] süreç temizliği (GUI açmadan önce)"
pkill -f "explorer-renderer" 2>/dev/null || true
pkill -f "Lertivaint Explorer Renderer" 2>/dev/null || true
pkill -f "Lertivaint Explorer Helper" 2>/dev/null || true
sleep 1
echo "[golden-url-smoke] sıradaki: bash scripts/mac-explorer-launch-trace.sh"