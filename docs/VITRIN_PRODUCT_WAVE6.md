# Vitrin ürün dalgası 6 (P41 sonrası)

`lertivault.xyz` — `product.chromeShellWavesTourStampPr` + altıncı kabuk durum satırı.

## Kabul

```bash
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

Önkoşul: [VITRIN_PRODUCT_WAVE5.md](VITRIN_PRODUCT_WAVE5.md) · Chrome P41 **#756**

Sonrası: Chrome P42 — [SHELL_CHROME_P42_MERGE.md](SHELL_CHROME_P42_MERGE.md) · [VITRIN_PRODUCT_WAVE7.md](VITRIN_PRODUCT_WAVE7.md)