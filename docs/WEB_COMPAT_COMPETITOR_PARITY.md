# Web uyumluluk — rakip olgunluğu (C9)

Motor = **CEF/Chromium**; ölçek C = ≥100 kategorili fixture + release regresyon (WPT tam matrisi değil).

| Kriter | Hedef |
|--------|-------|
| Fixture sayısı | ≥ 100 |
| Kategori etiketi | zorunlu |
| CEF pin prosedürü | `docs/CEF_BINARY_MATRIX.md` |

**CPF-6:** Explorer `shell_web_compat_parity_status` + `testdata/web-compat/cpf6-golden-live-urls.json` (Mac bundled smoke alt küme).

**Kapanış:** `verify-c9-web-compat-competitor.mjs` + `node scripts/verify-cpf6-web-compat.mjs`
