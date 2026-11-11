# İmzalı win/mac release (Faz 5)

Linux artefaktı bugün **imzasız**; Windows ve macOS için aynı `explorer-desktop` binary’si tag release’te üretilir. Kod imzalama ve notarization **CI secret’ları** ile (henüz zorunlu değil).

## Artefakt adları

| Platform | Dosya (tag `v*.*.*`) |
|----------|----------------------|
| Linux | `explorer-desktop-linux-<sha>` |
| Windows | `explorer-desktop-win-<sha>.exe` |
| macOS | `explorer-desktop-macos-<sha>` |

## Gelecek secret’lar (forge)

| Secret | Kullanım |
|--------|----------|
| `WINDOWS_CERTIFICATE_BASE64` | PFX (base64) |
| `WINDOWS_CERTIFICATE_PASSWORD` | PFX parolası |
| `APPLE_CERTIFICATE_BASE64` | Developer ID .p12 (base64) |
| `APPLE_CERTIFICATE_PASSWORD` | .p12 parolası |
| `APPLE_SIGNING_IDENTITY` | `Developer ID Application: …` |
| `APPLE_API_ISSUER`, `APPLE_API_KEY`, `APPLE_API_KEY_ID` | Notarization (API key) |

Secret yoksa workflow yalnızca unsigned binary yükler (`release.yml`).

## Yerel doğrulama

```bash
node scripts/verify-signed-release-docs.mjs
```

## Referans

- [RELEASE_CHANNEL.md](RELEASE_CHANNEL.md)
- [ADR-033](adr/033-signed-win-mac-release.md)
