#!/usr/bin/env bash
# Tek komut: main sync + doğrulama + unsigned macOS vitrin publish (yorum satırı gerekmez).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-vitrin-publish-auto] HATA: yalnızca macOS"
  exit 1
fi

if [[ "${MAC_VITRIN_SKIP_MAIN_SYNC:-}" == "1" ]]; then
  echo "[mac-vitrin-publish-auto] 1/3 main sync atlandı (MAC_VITRIN_SKIP_MAIN_SYNC=1, dal: $(git branch --show-current))"
else
  echo "[mac-vitrin-publish-auto] 1/3 main sync"
  bash "${ROOT}/scripts/mac-sync-main-for-vitrin.sh"
fi

echo "[mac-vitrin-publish-auto] 2/3 preflight"
bash "${ROOT}/scripts/explorer-publish-preflight.sh"

echo "[mac-vitrin-publish-auto] 3/3 publish (kabuk + iframe NTP; gerçek web için CEF gerekir)"
exec bash "${ROOT}/scripts/publish-vitrin-macos-unsigned.sh" "$@"