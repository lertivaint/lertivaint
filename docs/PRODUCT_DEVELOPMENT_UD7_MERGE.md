# UD7 → `main` (A1)

Plan: [PRODUCT_DEVELOPMENT_WAVE.md](PRODUCT_DEVELOPMENT_WAVE.md) · önceki kapı: [PRODUCT_DEVELOPMENT_MERGE_A0.md](PRODUCT_DEVELOPMENT_MERGE_A0.md)

| A1 | Madde | Çıktı |
|----|--------|--------|
| A1.PD1 | UD7.1–7.5 derinleştirme | `cursor/product-deepening-wave10-7ba5` · PR [#544](https://github.com/lertivaint/lertivaint/pull/544) |
| A1.PD2 | `verify-product-development-100` wave-10 | `verify-product-development-wave-10.mjs` |
| A1.PD3 | B7 operasyon (secret’lar forge’da) | [B7_FORGE_OPERATOR.md](B7_FORGE_OPERATOR.md) · `verify-b7-release-operator.mjs` · tag `v*.*.*` |

## Yerel doğrulama

```bash
node scripts/verify-product-development-wave-10.mjs
node scripts/verify-product-development-100.mjs
```

## Merge sırası

```text
#544 UD7 → main   (CI yeşil + auto-merge veya squash)
A1 dalı (#545+)  → main   (durum dokümanları, verify-100 wave-10)
```

**B7 imza/notarize:** kullanıcı secret’ları sağlayınca tag `v*` + `release.yml` — kod hazır, operasyon defer değil artık “ürün bitiş” adımı.
