# Son kullanıcı ürünü (%100 hedefi)

Geliştirici/repo **kod ürünü** PF01–15 + C1–C13 ile kapanır. Son kullanıcı ürünü ayrı ölçek:

| Parça | Durum | Kapı |
|-------|--------|------|
| Linux vitrin indirme (unsigned dev) | `deploy/lertivault-xyz/releases/` + `manifest.json` | `stage-vitrin-linux-release.mjs` |
| SHA256 + saha smoke | `SHA256SUMS`, klavye turu, dağıtım smoke | `verify-field-release-smoke.mjs` |
| macOS imzasız `.dmg` (vitrin) | Mac'te `publish-vitrin-macos-unsigned.sh` + deploy | [VITRIN_MACOS_PIPELINE.md](VITRIN_MACOS_PIPELINE.md) |
| macOS imzalı `.dmg` | İleride `APPLE_*` secret | `macDmgStatus: pending-signed-ci` |
| Vitrin dalga 14 | `endUserLinuxReleasePr` | `verify-vitrin-product-wave14.mjs` |

**Tek komut:**

```bash
node scripts/verify-end-user-product-100.mjs
```

**Yeniden paketleme (agent / CI):**

```bash
cargo build --release -p explorer-desktop
node scripts/stage-vitrin-linux-release.mjs
```

Deploy: `./scripts/deploy-lertivault-xyz.sh` (`releases/` değişince zorunlu).

**macOS %100:** `workflow_dispatch` veya tag `v*.*.*` ile `desktop-macos` job; secret yoksa unsigned binary — `.dmg` vitrine manuel veya CI artefakt yükleme. Bkz. [SIGNED_RELEASE.md](SIGNED_RELEASE.md), [MACOS_BETA_SOAK.md](MACOS_BETA_SOAK.md).