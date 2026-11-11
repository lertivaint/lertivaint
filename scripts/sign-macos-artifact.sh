#!/usr/bin/env bash
set -euo pipefail

BIN="${1:?usage: sign-macos-artifact.sh <binary-path>}"

if [[ ! -f "$BIN" ]]; then
  echo "[sign-mac] missing artifact: $BIN" >&2
  exit 1
fi

if [[ -z "${APPLE_CERTIFICATE_BASE64:-}" ]]; then
  echo "[sign-mac] skip — APPLE_CERTIFICATE_BASE64 not set"
  exit 0
fi

: "${APPLE_CERTIFICATE_PASSWORD:?APPLE_CERTIFICATE_PASSWORD required with certificate}"
: "${APPLE_SIGNING_IDENTITY:?APPLE_SIGNING_IDENTITY required}"

KEYCHAIN="${RUNNER_TEMP:-/tmp}/lertivaint-sign.keychain-db"
KEYCHAIN_PASS="${APPLE_KEYCHAIN_PASSWORD:-actions}"

echo "$APPLE_CERTIFICATE_BASE64" | base64 --decode > cert.p12

security create-keychain -p "$KEYCHAIN_PASS" "$KEYCHAIN"
security set-keychain-settings -lut 21600 "$KEYCHAIN"
security default-keychain -s "$KEYCHAIN"
security unlock-keychain -p "$KEYCHAIN_PASS" "$KEYCHAIN"
security import cert.p12 -k "$KEYCHAIN" -P "$APPLE_CERTIFICATE_PASSWORD" -T /usr/bin/codesign -T /usr/bin/security
security set-key-partition-list -S apple-tool:,apple:,codesign: -s -k "$KEYCHAIN_PASS" "$KEYCHAIN"

codesign --force --options runtime --sign "$APPLE_SIGNING_IDENTITY" "$BIN"
rm -f cert.p12

echo "[sign-mac] signed $BIN"
