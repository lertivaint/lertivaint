# macOS notarization (opt-in)

Apple **notarytool** gate; secret yoksa adım atlanır (`release.yml`).

## Önkoşul

1. `sign-macos-artifact.sh` ile imzalı binary (Developer ID).
2. Gelecekte `.app` bundle (`bundle.active: true`) → `stapler` mümkün.

## Forge secrets

| Secret | Açıklama |
|--------|----------|
| `APPLE_API_KEY_ID` | App Store Connect API key id |
| `APPLE_API_ISSUER` | Issuer UUID |
| `APPLE_API_KEY` veya `APPLE_API_KEY_BASE64` | `.p8` içeriği |

İmza sertifikası: bkz. [SIGNED_RELEASE.md](SIGNED_RELEASE.md) (`APPLE_CERTIFICATE_*`).

## Yerel

```bash
./scripts/notarize-macos-artifact.sh path/to/signed-binary
```

## Tauri bundle

`tauri.conf.json`:

- `bundle.createUpdaterArtifacts: true` — updater artifact üretimi hazır.
- `bundle.active: false` — CI hâlâ `cargo build` (installer sonraki adım).

## Referans

- [ADR-037](adr/037-notarization-updater-artifacts.md)
