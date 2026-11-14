# Vitrin ürün dalgası 11 (P46 sonrası)

`lertivault.xyz` — `product.chromeShellWavesParityPr` + on birinci kabuk durum satırı.

## Kabul

```bash
node scripts/verify-vitrin-product-wave11.mjs
node scripts/verify-vitrin-product-wave10.mjs
node scripts/verify-vitrin-product-wave9.mjs
node scripts/verify-vitrin-product-wave8.mjs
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

Önkoşul: [VITRIN_PRODUCT_WAVE10.md](VITRIN_PRODUCT_WAVE10.md) · Chrome P46 **#766**

Sonrası: Chrome P47 — [SHELL_CHROME_P47_MERGE.md](SHELL_CHROME_P47_MERGE.md)