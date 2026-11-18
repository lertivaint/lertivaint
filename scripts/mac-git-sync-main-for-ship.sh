#!/usr/bin/env bash
# Mac vitrin ship öncesi: yarım merge/pull çakışmalarını temizle, origin/main ile hizala.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "[sync-main] yalnızca macOS"
  exit 1
fi

REF="${SHIP_GIT_REF:-main}"

if git rev-parse -q --verify MERGE_HEAD >/dev/null 2>&1; then
  echo "[sync-main] yarım merge iptal (git merge --abort)…"
  git merge --abort || true
fi
if git rev-parse -q --verify REBASE_HEAD >/dev/null 2>&1; then
  echo "[sync-main] yarım rebase iptal…"
  git rebase --abort || true
fi

if ! git diff --quiet -- deploy/lertivault-xyz Cargo.lock 2>/dev/null || \
   ! git diff --cached --quiet -- deploy/lertivault-xyz Cargo.lock 2>/dev/null; then
  echo "[sync-main] yerel vitrin/Cargo stash…"
  git stash push -u -m "sync-main-$(date -u +%Y%m%dT%H%M%SZ)" -- deploy/lertivault-xyz Cargo.lock 2>/dev/null || \
    git stash push -m "sync-main" -- deploy/lertivault-xyz Cargo.lock 2>/dev/null || true
fi

git fetch origin "${REF}"
git checkout "${REF}"
git reset --hard "origin/${REF}"

echo "[sync-main] ok — HEAD $(git rev-parse --short HEAD) · $(grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml | head -1 | sed 's/.*"\(.*\)".*/\1/')"
echo "[sync-main] git pull KULLANMAYIN; ship script bu adımı zaten yapar."