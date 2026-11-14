# Vitrin ürün dalgası 7 (P42 sonrası)

`lertivault.xyz` — `product.chromeWaveMarkersSyncHtmlPr` + yedinci kabuk durum satırı.

## Kabul

```bash
node scripts/verify-vitrin-product-wave7.mjs
node scripts/verify-vitrin-product-wave6.mjs
node scripts/verify-vitrin-product-wave5.mjs
node scripts/verify-vitrin-product-wave4.mjs
node scripts/verify-vitrin-product-wave3.mjs
node scripts/verify-vitrin-product-wave2.mjs
node scripts/verify-vitrin-product-wave1.mjs
```

Deploy (yalnızca `deploy/lertivault-xyz/`, winlrt yasak):

```bash
LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh
```

Önkoşul: [VITRIN_PRODUCT_WAVE6.md](VITRIN_PRODUCT_WAVE6.md) · Chrome P42 **#758**

Sonrası: Chrome P43 — [SHELL_CHROME_P43_MERGE.md](SHELL_CHROME_P43_MERGE.md) · [VITRIN_PRODUCT_WAVE8.md](VITRIN_PRODUCT_WAVE8.md)