# Ürün dalı → `main` (A0)

Plan: [PRODUCT_DEVELOPMENT_WAVE.md](PRODUCT_DEVELOPMENT_WAVE.md) · durum: [PRODUCT_DEVELOPMENT_STATUS.md](PRODUCT_DEVELOPMENT_STATUS.md)

| A0 | Madde | Çıktı |
|----|--------|--------|
| A0.PD1 | UD0–UD6 kodu tek dalda | `cursor/product-development-wave-1-7ba5` · PR [#543](https://github.com/lertivaint/lertivaint/pull/543) |
| A0.PD2 | CI PR tetikleyicisi | `check` / `rust` / `web-compat` / `rust-matrix` |
| A0.PD3 | Yerel merge kapısı | `verify-product-development-merge-a0.mjs` |
| A0.PD4 | Operasyonel release (B7) | Forge secret’lar + tag `v*` → `release.yml` |

## Yerel doğrulama

```bash
node scripts/verify-product-development-merge-a0.mjs
```

## Merge sırası (öneri)

```text
#537 plan → integration → #477 → main
#543 product-development → main   (UD kapıları yeşil + review)
```

Stretch PR’lar merge hattına dahil değil — [STRETCH_STATUS.md](STRETCH_STATUS.md).

## B7 secret’lar (operasyon)

[docs/SIGNED_RELEASE.md](SIGNED_RELEASE.md) · [docs/UPDATER.md](UPDATER.md)

Secret yoksa release unsigned yükler; secret varken imza + notarize + updater imzaları dolar.
