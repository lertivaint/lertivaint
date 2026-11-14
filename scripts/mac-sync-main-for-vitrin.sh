#!/usr/bin/env bash
# Mac publish sonrası: deploy/lertivault-xyz/releases değişiklikleri pull'u engeller.
# Bu script stash + pull yapar, sonra diagnose çalıştırır.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

REL="deploy/lertivault-xyz/releases"

if ! git rev-parse --is-inside-work-tree &>/dev/null; then
  echo "[mac-sync-main] git repo değil"
  exit 1
fi

echo "[mac-sync-main] fetch origin/main…"
git fetch origin main

# Untracked updater-dev.json pull ile çakışır
if [[ -f "${REL}/updater-dev.json" ]] && ! git ls-files --error-unmute "${REL}/updater-dev.json" &>/dev/null; then
  echo "[mac-sync-main] kaldırılıyor (untracked): ${REL}/updater-dev.json"
  rm -f "${REL}/updater-dev.json"
fi

CHANGED=0
for f in Cargo.lock "${REL}/manifest.json" "${REL}/SHA256SUMS" "${REL}/updater-dev.json"; do
  if git status --porcelain -- "$f" 2>/dev/null | grep -q .; then
    CHANGED=1
    break
  fi
done

if [[ "${CHANGED}" -eq 1 ]]; then
  STASH_MSG="mac-vitrin-$(date -u +%Y%m%dT%H%M%SZ)"
  echo "[mac-sync-main] stash: vitrin publish artefaktları (${STASH_MSG})"
  git stash push -u -m "${STASH_MSG}" -- \
    Cargo.lock \
    "${REL}/manifest.json" \
    "${REL}/SHA256SUMS" \
    "${REL}/updater-dev.json" || true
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
echo "Sonraki adım: ./scripts/publish-vitrin-macos-unsigned.sh"