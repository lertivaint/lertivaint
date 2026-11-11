#!/usr/bin/env bash
# Isolated git-filter-repo rehearsal (does not touch source checkout).
set -euo pipefail

TARGET="${1:?usage: split-filter-rehearsal.sh core|integrations}"

case "$TARGET" in
  core | integrations) ;;
  *)
    echo "[split-rehearsal] unknown target: $TARGET" >&2
    exit 1
    ;;
esac

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

if ! command -v git-filter-repo >/dev/null 2>&1; then
  echo "[split-rehearsal] git-filter-repo not found" >&2
  exit 1
fi

node "$ROOT/scripts/split-filter-repo-plan.mjs"
SCRIPT="$ROOT/dist/split-${TARGET}-filter-repo.sh"
if [[ ! -f "$SCRIPT" ]]; then
  echo "[split-rehearsal] missing $SCRIPT" >&2
  exit 1
fi

git clone --no-local "$ROOT" "$WORK/repo"
cd "$WORK/repo"
SPLIT_FILTER_EXECUTE=1 bash "$SCRIPT"

COUNT="$(git ls-files | wc -l)"
echo "[split-rehearsal] target=$TARGET tracked_files=$COUNT"
git ls-files | head -25

OUT="${REHEARSAL_ARCHIVE:-}"
if [[ -n "$OUT" ]]; then
  mkdir -p "$(dirname "$OUT")"
  tar -czf "$OUT" -C "$WORK/repo" .
  echo "[split-rehearsal] archive=$OUT"
fi
