# Tauri bundle (release)

`bundle.active: true` — geliştirme CI’si yine `cargo build -p explorer-desktop` kullanır; tag release’te Linux **AppImage** üretilir (UD7.5 ürün derinleştirme).

## Yerel

```bash
# Linux AppImage (webkit deps gerekir — bkz. release.yml desktop-linux)
TAURI_BUNDLES=appimage ./scripts/build-tauri-bundle.sh
```

## Release

Tag `v*.*.*` push’unda `desktop-linux` job `build-tauri-bundle.sh` çalıştırır; artefakt `dist/bundle/`.

| Platform | Tag release `TAURI_BUNDLES` |
|----------|------------------------------|
| Linux | `appimage` |
| macOS | `app,dmg` → imza/notarize `.app` |
| Windows | `nsis` → opsiyonel setup imzası |

## Referans

- [ADR-039](adr/039-tauri-app-bundle-release.md)
