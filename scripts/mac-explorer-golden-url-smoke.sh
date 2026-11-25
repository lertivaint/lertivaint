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
GOLDEN_LIMIT="${LERTIVAINT_GOLDEN_URL_LIMIT:-0}"
if [[ "${GOLDEN_LIMIT}" =~ ^[0-9]+$ ]] && [[ "${GOLDEN_LIMIT}" -gt 0 ]] && [[ "${#URLS[@]}" -gt "${GOLDEN_LIMIT}" ]]; then
  echo "[golden-url-smoke] limit=${GOLDEN_LIMIT} (LERTIVAINT_GOLDEN_URL_LIMIT)"
  URLS=("${URLS[@]:0:GOLDEN_LIMIT}")
fi

CLEANUP="${ROOT}/scripts/mac-explorer-smoke-renderer-cleanup.sh"
golden_url_smoke_cleanup() {
  if [[ -x "${CLEANUP}" ]]; then
    bash "${CLEANUP}"
  fi
}

fail=0
for url in "${URLS[@]}"; do
  golden_url_smoke_cleanup
  echo "[golden-url-smoke] --- ${url}"
  if ! bash "${SMOKE}" "${APP}" "${url}"; then
    echo "[golden-url-smoke] FAIL ${url}"
    fail=$((fail + 1))
  else
    echo "[golden-url-smoke] OK ${url}"
  fi
  golden_url_smoke_cleanup
done

if [[ "${fail}" -gt 0 ]]; then
  echo "[golden-url-smoke] ${fail} URL başarısız"
  exit 1
fi
echo "[golden-url-smoke] tüm golden URL'ler geçti"
# Smoke her URL için ayrı renderer/helper başlatır; GUI açılmadan önce kaldır.
echo "[golden-url-smoke] süreç temizliği (GUI açmadan önce)"
golden_url_smoke_cleanup
echo "[golden-url-smoke] sıradaki: bash scripts/mac-explorer-launch-trace.sh"