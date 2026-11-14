# Vitrin ürün dalgası 1 (P31 sonrası)

`lertivault.xyz` — kaynak durumu `releases/manifest.json` `product` alanı; **`.dmg` yoksa** tablo boş kalır.

## Kabul

```bash
node scripts/verify-vitrin-product-wave1.mjs
```

Deploy (yalnızca `deploy/lertivault-xyz/`, winlrt yasak):

```bash
LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh
```

Sonrası: [VITRIN_PRODUCT_WAVE2.md](VITRIN_PRODUCT_WAVE2.md)