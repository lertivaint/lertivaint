#!/usr/bin/env bash
# Push filtered repo to remote (requires secrets — see ADR-044).
set -euo pipefail

TARGET="${1:?usage: split-push-execute.sh core|integrations}"

: "${SPLIT_PUSH_TOKEN:?SPLIT_PUSH_TOKEN required}"
: "${SPLIT_PUSH_CONFIRM:?set SPLIT_PUSH_CONFIRM to target name (core or integrations)}"

if [[ "$SPLIT_PUSH_CONFIRM" != "$TARGET" ]]; then
  echo "[split-push] SPLIT_PUSH_CONFIRM must equal $TARGET" >&2
  exit 1
fi

if [[ "$TARGET" == "core" ]]; then
  REMOTE="${SPLIT_CORE_REMOTE:-}"
else
  REMOTE="${SPLIT_INTEGRATIONS_REMOTE:-}"
fi

if [[ -z "$REMOTE" ]]; then
  echo "[split-push] remote URL not set for $TARGET" >&2
  exit 1
fi

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT

if ! command -v git-filter-repo >/dev/null 2>&1; then
  echo "[split-push] git-filter-repo not found" >&2
  exit 1
fi

git clone --no-local "$ROOT" "$WORK/repo"
node "$ROOT/scripts/split-filter-repo-plan.mjs"
cd "$WORK/repo"
SPLIT_FILTER_EXECUTE=1 bash "$ROOT/dist/split-${TARGET}-filter-repo.sh"

git remote add origin "$REMOTE"
git branch -M main 2>/dev/null || true

OWNER=""
REPO=""
if [[ "$REMOTE" =~ ^git@github\.com:([^/]+)/(.+)$ ]]; then
  OWNER="${BASH_REMATCH[1]}"
  REPO="${BASH_REMATCH[2]%.git}"
elif [[ "$REMOTE" =~ https://github\.com/([^/]+)/([^/.]+) ]]; then
  OWNER="${BASH_REMATCH[1]}"
  REPO="${BASH_REMATCH[2]}"
fi

if [[ -n "$OWNER" && -n "$REPO" ]]; then
  URL="https://x-access-token:${SPLIT_PUSH_TOKEN}@github.com/${OWNER}/${REPO}.git"
  git push "$URL" HEAD:main
else
  echo "[split-push] unsupported remote URL format: $REMOTE" >&2
  exit 1
fi

echo "[split-push] pushed $TARGET to $REMOTE"
