# Tauri bundle (release)

`bundle.active: true` — geliştirme CI’si yine `cargo build -p explorer-desktop` kullanır; tag release’te Linux **AppImage** üretilir.

## Yerel

```bash
# Linux AppImage (webkit deps gerekir — bkz. release.yml desktop-linux)
TAURI_BUNDLES=appimage ./scripts/build-tauri-bundle.sh
```

## Release

Tag `v*.*.*` push’unda `desktop-linux` job `build-tauri-bundle.sh` çalıştırır; artefakt `dist/bundle/`.

macOS `.app` / Windows NSIS sonraki adım (`TAURI_BUNDLES=dmg` / `nsis`).

## Referans

- [ADR-039](adr/039-tauri-app-bundle-release.md)
