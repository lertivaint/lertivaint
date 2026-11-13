# Ürün geliştirme durumu

Plan: [PRODUCT_DEVELOPMENT_WAVE.md](PRODUCT_DEVELOPMENT_WAVE.md)

| Dal | Kapanan maddeler | Verify |
|-----|------------------|--------|
| `cursor/product-development-wave-1-7ba5` | UD2.1, UD3.1, UD1.2 (kısmi) | `verify-product-development-wave-1.mjs` |
| aynı dal (wave 2) | UD2.2, UD1.1, UD1.3 | `verify-product-development-wave-2.mjs` |
| aynı dal (wave 3) | UD2.3, UD1.4 | `verify-product-development-wave-3.mjs` |
| aynı dal (wave 4) | UD2.5, UD1.5 | `verify-product-development-wave-4.mjs` |
| aynı dal (wave 5) | UD3.2, UD2.4, UD1.6 | `verify-product-development-wave-5.mjs` |
| aynı dal (wave 6) | UD3.3, UD4.1 | `verify-product-development-wave-6.mjs` |
| aynı dal (wave 7) | UD4.2, UD4.3, UD5.1 | `verify-product-development-wave-7.mjs` |
| aynı dal (wave 8) | UD5.2 | `verify-product-development-wave-8.mjs` |
| aynı dal (wave 9) | UD6.1, UD6.2, UD6.3, UD0 stretch | `verify-product-development-wave-9.mjs` |
| aynı dal (A0) | CI branch + merge kapısı | `verify-product-development-merge-a0.mjs` |
| `cursor/product-deepening-wave10-7ba5` | UD7.1–UD7.5 + CEF `OnTitleChange` başlık | `verify-product-development-wave-10.mjs` |

**Sıradaki madde:** **B3** CEF üretim smoke / canlı paint derinleştirme · **B7 imza** operasyon defer ([STRETCH_STATUS](STRETCH_STATUS.md))

| Dal | B10 `tabs.query` ↔ kabuk |
|-----|--------------------------|
| `cursor/b10-tabs-shell-bridge-7ba5` | `active_tabs_query_snapshot` + runtime host | `verify-b10-extensions-mvp.mjs` |

**Tamamlandı:** UD0–UD7 + yer imi çubuğu + CEF message loop **`main`** ([#563](https://github.com/lertivaint/lertivaint/pull/563) squash) · `verify-product-development-100` (10 wave)

```bash
node scripts/verify-product-development-100.mjs
```
