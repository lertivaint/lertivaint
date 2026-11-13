# Dağıtım ürün %100 (B7)

## Linux tag release (minimum)

1. Tag `v*.*.*` → `release.yml` job `desktop-linux` artefaktı.
2. Manuel doğrulama: `workflow_dispatch` ile release workflow tetiklenebilir (secret olmadan unsigned).

## Win / macOS

Matris `desktop-windows` / `desktop-macos` — secret yoksa unsigned (documented). Bkz. [SIGNED_RELEASE.md](SIGNED_RELEASE.md).

## Updater staging dry-run

```bash
node scripts/dry-run-updater-staging.mjs
```

`LERTIVAINT_RELEASE_CHANNEL=staging` + mock `updater.json` (imza yok / PLACEHOLDER).

## Secrets + fake CI

| Secret | Fake/staging |
|--------|----------------|
| `UPDATER_SIGNING_PRIVATE_KEY` | unset → `finalize-updater-manifest` skip (log) |
| `WINDOWS_*`, `APPLE_*` | unset → unsigned artefakt |

```bash
bash scripts/run-distribution-product-smoke.sh
node scripts/verify-b7-distribution-product.mjs
```
