# Vitrin ürün dalgası 4 (P39 sonrası)

`lertivault.xyz` — `product.chromeWaveMarkersSyncPr` + dördüncü kabuk durum satırı.

## Kabul

```bash
node scripts/verify-vitrin-product-wave4.mjs
node scripts/verify-vitrin-product-wave3.mjs
node scripts/verify-vitrin-product-wave2.mjs
node scripts/verify-vitrin-product-wave1.mjs
```

Deploy (yalnızca `deploy/lertivault-xyz/`, winlrt yasak):

```bash
LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh
```

Önkoşul: [VITRIN_PRODUCT_WAVE3.md](VITRIN_PRODUCT_WAVE3.md) · Chrome P39 **#752**

Sonrası: Chrome P40 — [SHELL_CHROME_P40_MERGE.md](SHELL_CHROME_P40_MERGE.md) · [VITRIN_PRODUCT_WAVE5.md](VITRIN_PRODUCT_WAVE5.md)