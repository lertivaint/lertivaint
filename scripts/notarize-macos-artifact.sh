#!/usr/bin/env bash
# Submit signed macOS artifact to Apple notary service (opt-in secrets).
set -euo pipefail

BIN="${1:?usage: notarize-macos-artifact.sh <signed-binary-path>}"

if [[ ! -f "$BIN" ]]; then
  echo "[notarize] missing artifact: $BIN" >&2
  exit 1
fi

if [[ -z "${APPLE_API_KEY_ID:-}" || -z "${APPLE_API_ISSUER:-}" ]]; then
  echo "[notarize] skip — APPLE_API_KEY_ID / APPLE_API_ISSUER not set"
  exit 0
fi

if [[ -z "${APPLE_API_KEY:-}" && -z "${APPLE_API_KEY_BASE64:-}" ]]; then
  echo "[notarize] skip — provide APPLE_API_KEY or APPLE_API_KEY_BASE64" >&2
  exit 1
fi

KEY_FILE="${RUNNER_TEMP:-/tmp}/AuthKey_${APPLE_API_KEY_ID}.p8"
if [[ -n "${APPLE_API_KEY_BASE64:-}" ]]; then
  echo "$APPLE_API_KEY_BASE64" | base64 --decode > "$KEY_FILE"
elif [[ -n "${APPLE_API_KEY:-}" ]]; then
  printf '%s' "$APPLE_API_KEY" > "$KEY_FILE"
fi
chmod 600 "$KEY_FILE"

ZIP="notarize-upload.zip"
rm -f "$ZIP"
ditto -c -k --keepParent "$BIN" "$ZIP" 2>/dev/null || zip -j "$ZIP" "$BIN"

xcrun notarytool submit "$ZIP" \
  --key "$KEY_FILE" \
  --key-id "$APPLE_API_KEY_ID" \
  --issuer "$APPLE_API_ISSUER" \
  --wait

if [[ "$BIN" == *.app ]]; then
  xcrun stapler staple "$BIN" || echo "[notarize] staple skipped (needs .app bundle)"
else
  echo "[notarize] staple skipped for raw binary — enable Tauri bundle for ticket stapling"
fi

rm -f "$ZIP" "$KEY_FILE"
echo "[notarize] completed for $(basename "$BIN")"
