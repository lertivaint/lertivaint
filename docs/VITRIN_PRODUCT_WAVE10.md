# Vitrin ürün dalgası 10 (P45 sonrası)

`lertivault.xyz` — `product.chromeShellWavesSnapshotWavePr` + onuncu kabuk durum satırı.

## Kabul

```bash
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

Önkoşul: [VITRIN_PRODUCT_WAVE9.md](VITRIN_PRODUCT_WAVE9.md) · Chrome P45 **#764**

Sonrası: Chrome P46 — [SHELL_CHROME_P46_MERGE.md](SHELL_CHROME_P46_MERGE.md) · [VITRIN_PRODUCT_WAVE11.md](VITRIN_PRODUCT_WAVE11.md)