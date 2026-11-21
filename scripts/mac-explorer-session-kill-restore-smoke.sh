#!/usr/bin/env bash
# CPF-4 W17 — Mac kill→restore golden (Rust roundtrip + opsiyonel stamp).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
STAMP="cpf4-session-kill-restore-v1"

echo "=== mac-explorer-session-kill-restore-smoke (W17) ==="
node "${ROOT}/scripts/session-kill-restore-smoke.mjs"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: mac stamp (non-mac)"
  exit 0
fi

STAMP_DIR="${HOME}/Library/Application Support/lertivaint"
mkdir -p "${STAMP_DIR}"
printf '%s\n' "${STAMP}" > "${STAMP_DIR}/shell-kill-restore-smoke.ok"
export LERTIVAINT_SHELL_KILL_RESTORE_OK="${STAMP}"
echo "[w17] wrote stamp ${STAMP_DIR}/shell-kill-restore-smoke.ok"
echo "[w17] golden_flow=${CPF4_SESSION_KILL_RESTORE_GOLDEN:-persist_kill_restore}"
echo "[w17] ok"