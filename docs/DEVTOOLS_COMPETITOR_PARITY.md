# DevTools — rakip olgunluğu (C11)

Chromium gömülü panel **değil**; CEF remote debugging + güvenlik = ölçek C %100.

| Özellik | Durum |
|---------|-------|
| Varsayılan kapalı | ✓ |
| Kullanıcı opt-in port | ✓ B11 |
| Güvenlik (localhost, Chrome’dan sıkı) | ✓ SEC %100 rubrik |
| Güvenlik uyarısı dokümante | ✓ |
| Health smoke port açık | ✓ `verify-b11` |

**CPF-8:** `shell_devtools_parity_status` + DOM inspect fixture `testdata/devtools/cpf8-inspect-fixture.json`.

**Elements/DOM (ED-0):** Motor %100; uygulama içi çekmece ED-1’de — ölçüm `elements_*_percent` · plan [CPF8_ELEMENTS_DOM_100_PLAN.md](CPF8_ELEMENTS_DOM_100_PLAN.md).

**CPF-8R-0:** inspect fixture kataloğu + güvenli varsayılanlar (`cpf8r0-catalog-v1`, settings motor satırı).

**Kapanış:** `verify-c11-devtools-competitor.mjs` + `node scripts/verify-cpf8r0-devtools-catalog.mjs` + `node scripts/verify-cpf8-devtools.mjs`
