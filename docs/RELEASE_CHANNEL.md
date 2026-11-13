# Güncelleme kanalı

## Sürümleme

[Semantic Versioning](https://semver.org): `vMAJOR.MINOR.PATCH` tag’leri.

| Kanal | Tag örneği | Hedef |
|-------|------------|--------|
| **Stable** | `v0.1.0` | Üretim masaüstü + servisler |
| **Patch / security** | `v0.1.1` | Yalnızca güvenlik düzeltmeleri |
| **Dev** | `main` branch artefactları | CI artifact (imasız) |
| **Staging** | `LERTIVAINT_RELEASE_CHANNEL=staging` | B7 updater dry-run (`dry-run-updater-staging.mjs`) |

## Release akışı

1. `CHANGELOG.md` güncelle (Unreleased → sürüm başlığı).  
2. Tag oluştur ve push: `git tag v0.1.0 && git push origin v0.1.0`  
3. Workflow [`.github/workflows/release.yml`](../.github/workflows/release.yml) çalışır:
   - Crate kaynak tarball  
   - Linux / Windows / macOS `explorer-desktop` binary (unsigned; imza için bkz. [SIGNED_RELEASE.md](SIGNED_RELEASE.md))  
   - GitHub Release + otomatik not taslağı  
4. Güvenlik yamaları: `docs/BUG_BOUNTY.md` triyaj sonrası aynı akış, **patch** bump.

## Not üretimi

```bash
node scripts/render-release-notes.mjs v0.1.0
```

Çıktı GitHub Release gövdesi veya PR özeti için kullanılır.

## Otomatik güncelleme

Tauri updater spike: bkz. [UPDATER.md](UPDATER.md). Release asset **`updater.json`**; runtime `LERTIVAINT_UPDATER=1` ile opt-in kontrol.

Üretim kanalı env:

```bash
export LERTIVAINT_RELEASE_CHANNEL=stable   # veya tag ile eşleşen v1.2.3
export LERTIVAINT_UPDATER=1
export LERTIVAINT_UPDATER_ENDPOINT=https://github.com/OWNER/REPO/releases/download/v1.2.3/updater.json
```

E7 gate: `evaluate_distribution_production_gate()` — bkz. [DISTRIBUTION_PRODUCTION.md](DISTRIBUTION_PRODUCTION.md).
