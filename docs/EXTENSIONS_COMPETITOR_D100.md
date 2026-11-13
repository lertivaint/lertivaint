# Uzantılar — rakip derinliği %100 (ölçek D, C10)

Chrome/Firefox **MV3** referansı (mağaza yok, kurumsal sideload): genişletilmiş API yüzeyi + host stub’ları.

| Alan | Durum | Kod |
|------|--------|-----|
| Core MV3 (runtime, storage.local, tabs) | ✓ | `MVP_API_IDS`, `load_mvp_smoke_extension` |
| D100 MV3 (sync, messaging, action, options, content) | ✓ | `D100_API_IDS`, `load_mvp_smoke_extension_d100` |
| Kurallı payload | ✓ | `extensions/builtin/mvp-smoke/storage.json` + `rules_sha256_hex` |
| Derinlik kapısı | ✓ | `c10_extensions_depth_competitor_gate` |
| Explorer host | ✓ | `extension_runtime_host_status` + uzantılar paneli |

```bash
node scripts/verify-c10-deepening-d100.mjs
```

**Ölçek C** (`verify-c10-extensions-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
