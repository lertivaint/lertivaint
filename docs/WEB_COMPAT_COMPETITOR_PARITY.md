# Web uyumluluk — rakip olgunluğu (C9)

Motor = **CEF/Chromium**; ölçek C = ≥100 kategorili fixture + release regresyon (WPT tam matrisi değil).

| Kriter | Hedef |
|--------|-------|
| Fixture sayısı | ≥ 100 |
| Kategori etiketi | zorunlu |
| CEF pin prosedürü | `docs/CEF_BINARY_MATRIX.md` |

**CPF-6 program R0 (saha):** `cpf6-web-compat-baseline-v1` — `field_tier`, `field_completeness_percent`, `shell_export_web_compat_parity_status_json` → `docs/CPF6_WEB_COMPAT_100.md` · `verify-cpf6-web-compat-r0-baseline.mjs`.

**CPF-6:** Explorer `shell_web_compat_parity_status` + `testdata/web-compat/cpf6-golden-live-urls.json` (Mac bundled smoke alt küme).

**CPF-6R-1:** `scripts/mac-explorer-golden-url-smoke.sh` + ayarlar motor smoke kısayolları (`verify-cpf6r1-golden-smoke.mjs`).

**CPF-6R-2:** GitHub `web-compat-regression` issue şablonu + `docs/WEB_COMPAT_BREAKAGE_REPORT.md` (`verify-cpf6r2-breakage-report.mjs`).

**CPF-6R-3:** `testdata/web-compat/cpf6-wpt-subset.json` + `web-compat.yml` `wpt-subset-gate` (`verify-cpf6r3-wpt-subset.mjs`).

**CPF-6R-4:** `cpf6-golden-live-urls.json` tam 50 URL; `scripts/sync-cpf6-golden-live-50.mjs` (`verify-cpf6r4-golden-fifty.mjs`).

**CPF-6R-7:** CPF-6R-0…4 program kapanışı (`shell_cpf6r_program_parity_status`, `verify-cpf6r7-program-signoff.mjs`).

**Kapanış:** `verify-c9-web-compat-competitor.mjs` + `node scripts/verify-cpf6-web-compat.mjs`
