# Vitrin ürün dalgası 5 (P40 sonrası)

`lertivault.xyz` — `product.chromeShellWavesTourPr` + beşinci kabuk durum satırı.

## Kabul

```bash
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

Önkoşul: [VITRIN_PRODUCT_WAVE4.md](VITRIN_PRODUCT_WAVE4.md) · Chrome P40 **#754**

Sonrası: Chrome P41 — [SHELL_CHROME_P41_MERGE.md](SHELL_CHROME_P41_MERGE.md) · [VITRIN_PRODUCT_WAVE6.md](VITRIN_PRODUCT_WAVE6.md)