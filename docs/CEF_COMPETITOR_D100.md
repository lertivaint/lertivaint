# CEF motor — rakip derinliği %100 (ölçek D, C3)

Chrome/Chromium **CEF gömülü motor** referansı: binary keşfi, subprocess modeli, OSR paint yolu, üretim profil kataloğu, platform pin matrisi, production smoke URL’leri.

| Alan | Durum | Kod |
|------|--------|-----|
| Binary detect | ✓ | `detect_cef_installation` |
| Subprocess stub | ✓ | `cef_subprocess_model_stub` |
| OSR / paint | ✓ | `cef_osr_paint_path_stub` |
| Profil kataloğu | ✓ | `production_renderer_profile_catalog` |
| Pin matrisi | ✓ | `docs/CEF_BINARY_MATRIX.md` |
| Smoke URL’leri | ✓ | `testdata/cef/production-smoke-urls.json` |
| Derinlik kapısı | ✓ | `c3_cef_depth_competitor_gate` |
| Explorer host | ✓ | `cef_engine_depth_host_status` |

```bash
node scripts/verify-c3-deepening-d100.mjs
```

**Ölçek C** (`verify-c3-cef-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
