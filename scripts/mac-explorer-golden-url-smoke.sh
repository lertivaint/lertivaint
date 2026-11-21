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
  mapfile -t URLS < <(
    node -e "
      const u = JSON.parse(require('fs').readFileSync(process.argv[1], 'utf8')).urls;
      if (!Array.isArray(u) || !u.length) process.exit(1);
      u.forEach((x) => console.log(x));
    " "${GOLDEN_JSON}"
  )
else
  URLS=(
    "https://example.com/"
    "https://www.google.com/"
    "https://lertivault.xyz/"
  )
fi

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