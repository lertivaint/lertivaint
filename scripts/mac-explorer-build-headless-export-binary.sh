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

for candidate in \
  "${TAURI_DIR}/target/release/explorer-desktop" \
  "${TAURI_DIR}/target/x86_64-apple-darwin/release/explorer-desktop" \
  "${TAURI_DIR}/target/aarch64-apple-darwin/release/explorer-desktop"; do
  if [[ -x "${candidate}" ]]; then
    echo "export EXPLORER_DESKTOP_BIN=${candidate}"
    echo "# sonra: bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh" >&2
    exit 0
  fi
done

echo "HATA: explorer-desktop release binary bulunamadı" >&2
exit 4