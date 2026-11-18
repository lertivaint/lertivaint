#!/usr/bin/env bash
# Mac publish sonrası: deploy/lertivault-xyz/releases değişiklikleri pull'u engeller.
# Bu script stash + pull yapar, sonra diagnose çalıştırır.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

BRANCH="$(git rev-parse --abbrev-ref HEAD 2>/dev/null || echo unknown)"
if [[ "${LERTIVAINT_SKIP_MAIN_SYNC:-}" == "1" ]] || [[ "${BRANCH}" != "main" ]]; then
  echo "[mac-sync-main] atlanıyor (branch=${BRANCH})"
  echo "[mac-sync-main] main kullanmak için: git switch main && git pull origin main"
  echo "[mac-sync-main] veya zorla sync: LERTIVAINT_SKIP_MAIN_SYNC=0 bash scripts/mac-sync-main-for-vitrin.sh"
  git log -1 --oneline
  exit 0
fi

REL="deploy/lertivault-xyz"
REL_RELEASES="${REL}/releases"

if ! git rev-parse --is-inside-work-tree &>/dev/null; then
  echo "[mac-sync-main] git repo değil"
  exit 1
fi

echo "[mac-sync-main] fetch origin/main…"
git fetch origin main

# Untracked release json pull ile çakışır
for untracked in "${REL_RELEASES}/updater-dev.json"; do
  if [[ -f "${untracked}" ]] && ! git ls-files -- "${untracked}" | grep -q .; then
    echo "[mac-sync-main] kaldırılıyor (untracked): ${untracked}"
    rm -f "${untracked}"
  fi
done

if git status --porcelain -- Cargo.lock "${REL}" 2>/dev/null | grep -q .; then
  STASH_MSG="mac-vitrin-$(date -u +%Y%m%dT%H%M%SZ)"
  echo "[mac-sync-main] stash: vitrin publish artefaktları (${STASH_MSG})"
  git stash push -u -m "${STASH_MSG}" -- Cargo.lock "${REL}" || true
fi

git checkout main
git pull origin main

echo "[mac-sync-main] bitti; HEAD:"
git log -1 --oneline

if [[ -x "${ROOT}/scripts/diagnose-mac-vitrin-tree.sh" ]]; then
  "${ROOT}/scripts/diagnose-mac-vitrin-tree.sh"
else
  grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1
fi

echo ""
echo "Sonraki adım (tek komut, önerilen):"
echo "  LERTIVAULT_SSH=... LERTIVAULT_PORT=... ./scripts/mac-vitrin-publish-auto.sh"
echo "  Gerçek web (CEF R3): ./scripts/mac-vitrin-publish-cef-auto.sh"
echo "veya adım adım:"
echo "  ./scripts/explorer-publish-preflight.sh"
echo "  ./scripts/publish-vitrin-macos-unsigned.sh"