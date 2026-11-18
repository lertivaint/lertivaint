#!/usr/bin/env bash
# main'de vitrin publish sonrası deploy/ değişiklikleri dal değişimini engeller.
# 0.0.18 çoklu sekme düzeltmesi (#814) — main merge öncesi tek komut.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
FIX_BRANCH="cursor/explorer-persist-osr-iframe-7ba5"
REL="deploy/lertivault-xyz"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[mac-use-018] HATA: yalnızca macOS"
  exit 1
fi

echo "[mac-use-018] 1/4 fetch ${FIX_BRANCH}"
git fetch origin "${FIX_BRANCH}"

if git status --porcelain -- Cargo.lock "${REL}" 2>/dev/null | grep -q .; then
  STASH_MSG="mac-vitrin-before-018-fix-$(date -u +%Y%m%dT%H%M%SZ)"
  echo "[mac-use-018] 2/4 stash yerel vitrin artefaktları (${STASH_MSG})"
  git stash push -u -m "${STASH_MSG}" -- Cargo.lock "${REL}" || true
else
  echo "[mac-use-018] 2/4 stash gerekmedi"
fi

echo "[mac-use-018] 3/4 checkout ${FIX_BRANCH}"
git checkout "${FIX_BRANCH}"
git pull --ff-only origin "${FIX_BRANCH}" 2>/dev/null || true

echo "[mac-use-018] 4/4 diagnose"
"${ROOT}/scripts/diagnose-mac-vitrin-tree.sh" || {
  echo "[mac-use-018] HATA: 0.0.18 + shell_fix_wave bekleniyordu"
  exit 1
}

echo ""
echo "[mac-use-018] hazır — DMG üretmek için:"
echo "  MAC_VITRIN_SKIP_MAIN_SYNC=1 ./scripts/mac-vitrin-publish-auto.sh"
echo "Kurulumda şerit: Premium · v0.0.18 · 0.0.18-multi-tab"