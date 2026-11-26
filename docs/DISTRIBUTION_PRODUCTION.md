# Dağıtım üretim (E7)

## Platform CI matrisi

[`.github/workflows/release.yml`](../.github/workflows/release.yml):

| Job | Platform | İmza | Notarize (tag) |
|-----|----------|------|----------------|
| `desktop-linux` | ubuntu | — | — |
| `desktop-windows` | windows | `sign-windows-artifact.ps1` | — |
| `desktop-macos` | macos | `sign-macos-artifact.sh` | `notarize-macos-artifact.sh` |

Tag `v*.*.*` → Tauri bundle + `publish` → `updater.json` + minisign (`finalize-updater-manifest.mjs`).

## Secrets (referans)

Bkz. [SIGNED_RELEASE.md](SIGNED_RELEASE.md): `WINDOWS_*`, `APPLE_*`, `UPDATER_SIGNING_PRIVATE_KEY`.

Arama pipeline (Bing `PC`, gelir kapısı): [DEPLOY.md](DEPLOY.md).

## Updater prod kanalı

- Runtime: `LERTIVAINT_UPDATER=1` + `LERTIVAINT_UPDATER_ENDPOINT` (HTTPS `updater.json`).
- Kanal: `LERTIVAINT_RELEASE_CHANNEL` (`stable`, `v1.2.3`, …) — [RELEASE_CHANNEL.md](RELEASE_CHANNEL.md).
- Gate: `lertiva_core::distribution::evaluate_distribution_production_gate()`.

## Doğrulama

```bash
node scripts/verify-cpf10-distribution.mjs
node scripts/verify-e7-distribution.mjs
node scripts/verify-cpf10-intel-field-signoff.mjs
node scripts/verify-cpf10-intel-field-chain.mjs
```

Mac operatör: `bash scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"` (`cpf10-intel-field-chain-v1`).
