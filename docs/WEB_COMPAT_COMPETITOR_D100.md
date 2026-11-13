# Web uyumluluk — rakip derinliği %100 (ölçek D, C9)

Chrome/Firefox **platform** referansı: geniş fixture kataloğu + kategori kapsamı + özellik stub’ları (motor = CEF).

| Alan | Durum | Kod |
|------|--------|-----|
| ≥100 fixture + kategori (C) | ✓ | `testdata/web-compat/fixtures.json` |
| Kategori çeşitliliği | ✓ | `fixture_category_stats` (≥15) |
| Platform yüzey stub | ✓ | `D100_WEB_SURFACES`, `feature_detection_stubs` |
| Üretim kapısı | ✓ | `evaluate_web_compat_production_gate` |
| Derinlik kapısı | ✓ | `c9_web_compat_depth_competitor_gate` |
| Explorer host | ✓ | `web_compat_depth_host_status` |

```bash
node scripts/verify-c9-deepening-d100.mjs
```

**Ölçek C** (`verify-c9-web-compat-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
