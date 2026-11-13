# Dağıtım — rakip derinliği %100 (ölçek D, C7)

Release kanalı, updater endpoint, imzalı release matrisi, Linux tag CI, Win/macOS unsigned fallback, staging dry-run.

| Alan | Durum | Kod |
|------|--------|-----|
| Release kanalları | ✓ | `D100_RELEASE_CHANNELS` |
| Updater prod gate | ✓ | `evaluate_distribution_production_gate` |
| İmzalı release | ✓ | `docs/SIGNED_RELEASE.md` |
| Linux workflow | ✓ | `.github/workflows/release.yml` |
| Staging dry-run | ✓ | `dry-run-updater-staging.mjs` |
| Derinlik kapısı | ✓ | `c7_distribution_depth_competitor_gate` |
| Explorer host | ✓ | `distribution_depth_host_status` |

```bash
node scripts/verify-c7-deepening-d100.mjs
```

**Ölçek C** (`verify-c7-distribution-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
