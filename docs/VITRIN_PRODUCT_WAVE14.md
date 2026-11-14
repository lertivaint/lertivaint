# Vitrin ürün dalgası 14 (son kullanıcı Linux dev)

`lertivault.xyz` — `product.endUserLinuxRelease` + indirme tablosunda Linux dev binary; macOS imzalı kanal CI bekliyor.

## Kabul

```bash
node scripts/verify-vitrin-product-wave14.mjs
```

Deploy: `./scripts/deploy-lertivault-xyz.sh`

Önkoşul: kod ürünü C1 kapısı + `stage-vitrin-linux-release.mjs`

Sonrası: `node scripts/verify-end-user-product-100.mjs`