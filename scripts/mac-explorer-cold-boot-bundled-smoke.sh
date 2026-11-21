#!/usr/bin/env bash
# CPF-1R-2 — her turda taze CEF profili ile bundled smoke (soğuk IPC boot).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
APP="${1:-/Applications/Lertivaint Explorer.app}"
URL="${2:-https://example.com/}"
TRIES="${LERTIVAINT_COLD_BOOT_TRIES:-3}"

echo "=== mac-explorer-cold-boot-bundled-smoke ==="
echo "contract: cpf1-motor-cold-boot-v1"
echo "app: ${APP}"
echo "url: ${URL}"
echo "tries: ${TRIES} (Mac operatör hedefi: 10 — LERTIVAINT_COLD_BOOT_TRIES=10)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "skip: macOS only"
  exit 0
fi

n=1
while [[ "${n}" -le "${TRIES}" ]]; do
  echo "--- cold boot ${n}/${TRIES} ---"
  export LERTIVAINT_CEF_USER_DATA="${TMPDIR:-/tmp}/lertivaint-cold-boot-$$-${n}"
  rm -rf "${LERTIVAINT_CEF_USER_DATA}"
  if ! bash "${ROOT}/scripts/mac-explorer-bundled-renderer-smoke.sh" "${APP}" "${URL}"; then
    echo "HATA: cold boot ${n}/${TRIES} FAIL"
    exit 1
  fi
  rm -rf "${LERTIVAINT_CEF_USER_DATA}"
  n=$((n + 1))
done

echo "OK: cold boot bundled smoke ${TRIES}/${TRIES}"