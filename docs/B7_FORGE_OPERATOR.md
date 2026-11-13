# B7 — Forge secret’ları ve tag release (operatör)

Kod hazır; **değerler yalnızca GitHub Actions secrets** (veya eşdeğer forge) üzerinde. Chat’e secret **yapıştırmayın**.

Kaynak: [SIGNED_RELEASE.md](SIGNED_RELEASE.md) · A1: [PRODUCT_DEVELOPMENT_UD7_MERGE.md](PRODUCT_DEVELOPMENT_UD7_MERGE.md)

## 1. Secret listesi (isimler)

| Secret | Zorunlu | Açıklama |
|--------|---------|----------|
| `WINDOWS_CERTIFICATE_BASE64` | Win imza | PFX base64 |
| `WINDOWS_CERTIFICATE_PASSWORD` | Win imza | PFX parolası |
| `APPLE_CERTIFICATE_BASE64` | mac imza | Developer ID .p12 base64 |
| `APPLE_CERTIFICATE_PASSWORD` | mac imza | .p12 parolası |
| `APPLE_SIGNING_IDENTITY` | mac imza | `Developer ID Application: …` |
| `APPLE_API_ISSUER` | notarize | App Store Connect API |
| `APPLE_API_KEY` | notarize | .p8 içeriği |
| `APPLE_API_KEY_ID` | notarize | Key ID |
| `UPDATER_SIGNING_PRIVATE_KEY` | updater | minisign **private** (base64) |

Secret **yoksa** `release.yml` unsigned artefakt yükler; notarize script **0 ile çıkar** (bilinçli degrade).

## 2. Forge’da ekleme (GitHub)

1. Repo → **Settings** → **Secrets and variables** → **Actions**
2. **New repository secret** ile tablodaki isimleri tek tek ekleyin
3. `main` üzerinde tag release yetkisi olan workflow’ların secret’ları okuyabildiğini doğrulayın

## 3. Tag release tetikleme

```bash
git fetch origin main
git tag -a v0.0.2 -m "B7 product release" <main-sha>
git push origin v0.0.2
```

Alternatif: GitHub **Actions** → `release.yml` → **Run workflow** (dispatch izni varsa).

Beklenen job’lar: `desktop-linux` (AppImage tag’de), `desktop-windows`, `desktop-macos`, `publish`.

## 4. Secret’sız smoke (yerel / CI benzeri)

```bash
node scripts/verify-b7-distribution-product.mjs
node scripts/verify-b7-release-operator.mjs
bash scripts/run-distribution-product-smoke.sh
node scripts/dry-run-updater-staging.mjs
```

## 5. Secret’lı sonrası kontrol

- Release artefaktlarında checksum: `scripts/hash-release-artifacts.mjs`
- Updater manifest: `scripts/finalize-updater-manifest.mjs`
- macOS: `scripts/notarize-macos-artifact.sh` log’unda staple

```bash
node scripts/verify-product-development-merge-a1.mjs
```
