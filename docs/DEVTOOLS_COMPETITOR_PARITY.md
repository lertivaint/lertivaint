# DevTools — rakip olgunluğu (C11)

Chromium gömülü panel **değil**; CEF remote debugging + güvenlik = ölçek C %100.

| Özellik | Durum |
|---------|-------|
| Varsayılan kapalı | ✓ |
| Kullanıcı opt-in port | ✓ B11 |
| Güvenlik uyarısı dokümante | ✓ |
| Health smoke port açık | ✓ `verify-b11` |

**CPF-8:** `shell_devtools_parity_status` + DOM inspect fixture `testdata/devtools/cpf8-inspect-fixture.json`.

**CPF-8R-0:** inspect fixture kataloğu + güvenli varsayılanlar (`cpf8r0-catalog-v1`, settings motor satırı).

**Kapanış:** `verify-c11-devtools-competitor.mjs` + `node scripts/verify-cpf8r0-devtools-catalog.mjs` + `node scripts/verify-cpf8-devtools.mjs`
