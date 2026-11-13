# CEF güncellemesi — fixture regresyonu (B9)

`third_party/cef` veya `CEF_BINARY_MATRIX` pin değiştiğinde:

1. `docs/CEF_BINARY_MATRIX.md` satırını güncelle ve ADR notu.
2. `testdata/cef/production-smoke-urls.json` + `testdata/web-compat/fixtures.json` gözden geçir.
3. Yerel:
   ```bash
   bash scripts/run-cef-production-smoke.sh
   bash scripts/run-web-compat-product-smoke.sh
   ```
4. CI: `web-compat`, `cef production smoke (B3)` yeşil olmadan release tag atma.
5. Kırılan public fixture → kaldır veya `internal` + mock URL ile değiştir; katalog **≥ 50** kalsın.
