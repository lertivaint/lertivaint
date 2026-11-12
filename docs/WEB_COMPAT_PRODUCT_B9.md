# Web uyumluluk ürün %100 (B9)

## Fixture kataloğu (ürün)

- **≥ 50** giriş: `testdata/web-compat/fixtures.json`
- Her giriş: `id`, `url`, `tier`, **`category`** (ör. `navigation`, `lertiva`, `encoding`)
- Bakım: `node scripts/expand-web-compat-fixtures.mjs` (idempotent)

## CI

| Workflow | Ne zaman | Amaç |
|----------|----------|------|
| `web-compat.yml` | PR + `main` + integration base | E9 + ürün smoke |
| `release.yml` → `web-compat-release-gate` | Tag `v*.*.*` / dispatch | Release candidate zorunlu |

## CEF sürüm bump

Bkz. [CEF_FIXTURE_REGRESSION.md](CEF_FIXTURE_REGRESSION.md): pin değişince fixture smoke + production URL listesi.

## Yerel

```bash
bash scripts/run-web-compat-product-smoke.sh
node scripts/verify-b9-web-compat-product.mjs
```
