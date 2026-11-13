# İmzalı win/mac release (Faz 5)

Linux artefaktı bugün **imzasız**; Windows ve macOS için aynı `explorer-desktop` binary’si tag release’te üretilir. Kod imzalama ve notarization **CI secret’ları** ile (henüz zorunlu değil).

## Ürün UD4.3 — notarize yolu

| Bileşen | Rol |
|---------|-----|
| `scripts/notarize-macos-artifact.sh` | `APPLE_API_*` secret’ları varken `notarytool submit` + staple |
| `.github/workflows/release.yml` | `desktop-macos` job’unda imza sonrası notarize çağrısı |
| `node scripts/verify-macos-desktop-beta-dbeta6.mjs` | İmza + notarize + release gate dokümantasyonu |

Secret yoksa notarize script **0 ile çıkar** (unsigned yükleme); secret varken tam ürün yolu.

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

| Secret | Kullanım |
|--------|----------|
| `UPDATER_SIGNING_PRIVATE_KEY` | Base64 minisign **private** key → `updater.json` imzaları |

## CI adımları

| Aşama | Script |
|-------|--------|
| Windows imza | `scripts/sign-windows-artifact.ps1` |
| macOS imza | `scripts/sign-macos-artifact.sh` |
| Checksum | `scripts/hash-release-artifacts.mjs` |
| Updater imzaları | `scripts/finalize-updater-manifest.mjs` |

## Yerel doğrulama

```bash
node scripts/verify-signed-release-docs.mjs
node scripts/hash-release-artifacts.mjs dist   # örnek dist klasörü
```

## Referans

- [RELEASE_CHANNEL.md](RELEASE_CHANNEL.md)
- [ADR-033](adr/033-signed-win-mac-release.md)
- [ADR-035](adr/035-release-signing-pipeline.md)
- [NOTARIZATION.md](NOTARIZATION.md)
