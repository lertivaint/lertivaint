# Vitrin ürün dalgası 3 (P38 sonrası)

`lertivault.xyz` — `product.chromeWaveMarkersPr` + üçüncü kabuk durum satırı.

## Kabul

```bash
node scripts/verify-vitrin-product-wave3.mjs
node scripts/verify-vitrin-product-wave2.mjs
node scripts/verify-vitrin-product-wave1.mjs
```

Deploy (yalnızca `deploy/lertivault-xyz/`, winlrt yasak):

```bash
LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh
```

Önkoşul: [VITRIN_PRODUCT_WAVE2.md](VITRIN_PRODUCT_WAVE2.md) · Chrome P38 **#750**

Sonrası: Chrome P39 — [SHELL_CHROME_P39_MERGE.md](SHELL_CHROME_P39_MERGE.md) · [VITRIN_PRODUCT_WAVE4.md](VITRIN_PRODUCT_WAVE4.md)