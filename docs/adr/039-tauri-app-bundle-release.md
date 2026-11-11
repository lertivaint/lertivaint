# ADR-039: Tauri bundle on tag release (Linux AppImage)

## Durum

Kabul — `bundle.active: true`; platform bundle matrisi kademeli.

## Karar

1. `bundle.active: true`, `createUpdaterArtifacts: true`.
2. `build-tauri-bundle.sh` + tag-only Linux AppImage in `release.yml`.
3. Win/mac bundle aynı script ile genişletilebilir (`TAURI_BUNDLES`).

## Sonraki

`.app` notarization + staple, NSIS imzalama, updater imzalı bundle URL’leri.
