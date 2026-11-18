#!/usr/bin/env bash
# Copy-paste-safe: PR #880 / macOS cef_initialize fix branch (no inline shell comments).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
BRANCH="cursor/mac-r3-cef-framework-dir-7ba5"
git fetch origin "${BRANCH}"
git switch -C "${BRANCH}" --track "origin/${BRANCH}"
echo "[mac-checkout-cef-init-fix] HEAD:"
git log -1 --oneline
grep -m1 'smoke_contract:' "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" || true
echo ""
echo "Sonraki:"
echo "  rm -rf \"\$HOME/Library/Application Support/lertivaint/cef\""
echo "  bash scripts/mac-vitrin-publish-cef-auto.sh"
echo "  bash scripts/mac-explorer-bundled-renderer-smoke.sh \"/Applications/Lertivaint Explorer.app\""