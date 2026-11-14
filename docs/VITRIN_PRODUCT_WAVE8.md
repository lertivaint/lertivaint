# Vitrin ürün dalgası 8 (P43 sonrası)

`lertivault.xyz` — `product.chromeShellWavesManifestPr` + sekizinci kabuk durum satırı.

## Kabul

```bash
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

Önkoşul: [VITRIN_PRODUCT_WAVE7.md](VITRIN_PRODUCT_WAVE7.md) · Chrome P43 **#760**

Sonrası: Chrome P44 — [SHELL_CHROME_P44_MERGE.md](SHELL_CHROME_P44_MERGE.md) · [VITRIN_PRODUCT_WAVE9.md](VITRIN_PRODUCT_WAVE9.md)