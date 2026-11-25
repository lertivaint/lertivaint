#!/usr/bin/env bash
# CPF-5 terminal %100: repodan explorer-desktop (headless export + LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT).
# Çıktı: eval ile EXPLORER_DESKTOP_BIN ayarlamak için export satırı.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"

if [[ "$(uname -s)" != "Darwin" ]]; then
  echo "HATA: yalnızca macOS" >&2
  exit 2
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "HATA: cargo yok — rustup kurun: https://rustup.rs" >&2
  exit 3
fi

TAURI_DIR="${ROOT}/apps/explorer-desktop/src-tauri"
echo "[build-headless-export] cargo build --release (explorer-desktop)…" >&2
(cd "${TAURI_DIR}" && cargo build --release -p explorer-desktop)

locate_release_explorer_desktop() {
  local c
  for c in \
    "${ROOT}/target/release/explorer-desktop" \
    "${ROOT}/target/x86_64-apple-darwin/release/explorer-desktop" \
    "${ROOT}/target/aarch64-apple-darwin/release/explorer-desktop" \
    "${TAURI_DIR}/target/release/explorer-desktop" \
    "${TAURI_DIR}/target/x86_64-apple-darwin/release/explorer-desktop" \
    "${TAURI_DIR}/target/aarch64-apple-darwin/release/explorer-desktop"; do
    if [[ -x "${c}" ]]; then
      echo "${c}"
      return 0
    fi
  done
  while IFS= read -r -d '' c; do
    if [[ -x "${c}" ]]; then
      echo "${c}"
      return 0
    fi
  done < <(
    find "${ROOT}/target" "${TAURI_DIR}/target" \
      -path '*/release/explorer-desktop' -type f -perm -111 -print0 2>/dev/null
  )
  return 1
}

if candidate="$(locate_release_explorer_desktop)"; then
  echo "export EXPLORER_DESKTOP_BIN=${candidate}"
  echo "# sonra: bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh" >&2
  echo "#        bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh" >&2
  exit 0
fi

echo "HATA: explorer-desktop release binary bulunamadı (workspace: ${ROOT}/target/release/)" >&2
exit 4