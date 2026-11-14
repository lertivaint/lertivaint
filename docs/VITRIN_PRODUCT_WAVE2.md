# Vitrin ürün dalgası 2 (P36 sonrası)

`lertivault.xyz` — `releases/manifest.json` `product.chromeA11yWave` + indirme durumu satırı.

## Kabul

```bash
node scripts/verify-vitrin-product-wave2.mjs
node scripts/verify-vitrin-product-wave1.mjs
```

Deploy (yalnızca `deploy/lertivault-xyz/`, winlrt yasak):

```bash
LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh
```

Önkoşul: [VITRIN_PRODUCT_WAVE1.md](VITRIN_PRODUCT_WAVE1.md) · Chrome P36 **#747**, P37 **#748**

Sonrası: Chrome P38 — [SHELL_CHROME_P38_MERGE.md](SHELL_CHROME_P38_MERGE.md) · [VITRIN_PRODUCT_WAVE3.md](VITRIN_PRODUCT_WAVE3.md)