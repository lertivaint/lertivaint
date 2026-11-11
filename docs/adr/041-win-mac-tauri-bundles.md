# ADR-041: Windows NSIS + macOS app/dmg bundles

## Durum

Kabul — tag-only; raw binary artefakt korunur.

## Karar

1. `release.yml`: win `nsis`, mac `app,dmg` via `build-tauri-bundle.sh`.
2. `stage-tauri-bundle-artifacts.sh` — `.app` dizinlerini `dist/bundle/` altına kopyalar.
3. macOS: `sign-macos-app-bundle.sh` + notarize `.app`.

## Sonraki

Stapled `.dmg` yükleme; NSIS Authenticode zorunlu gate.
