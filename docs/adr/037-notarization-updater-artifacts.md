# ADR-037: Notarization + updater artifacts flag

## Durum

Kabul.

## Karar

1. `notarize-macos-artifact.sh` — `notarytool submit --wait`, opt-in API key secrets.
2. `bundle.createUpdaterArtifacts: true` (installer hâlâ kapalı).
3. Release macOS job: sign → notarize.

## Sonraki

`bundle.active: true`, `.app` stapling, `cargo tauri build` release job.
