# Bing arama partner hazırlık paketi (ADR-470 F3b)

Mühendislik hazır; **başvuru ve PC kodu** iş geliştirme / hukuk onayı gerektirir.

| ID | Dosya | Amaç |
|----|--------|------|
| B1 | [bing-product-one-pager.md](./bing-product-one-pager.md) | Ürün özeti (1 sayfa) |
| B2 | [bing-technical-exhibit-v1.md](./bing-technical-exhibit-v1.md) | Teknik exhibit (URL, parametreler, kanallar) |
| B3 | [bing-application-checklist.csv](./bing-application-checklist.csv) + [bing-application-checklist.md](./bing-application-checklist.md) | A-checklist (Excel yerine CSV; Sheets’e aktarılabilir) |
| B4 | [bing-application-runbook.md](./bing-application-runbook.md) | Başvuru adımları |
| B5 | [bing-staging-pc-request.md](./bing-staging-pc-request.md) | Test `PC` talep şablonu |

Doğrulama:

```bash
node scripts/verify-search-provider-f3b.mjs
```

İlişkili: [ADR-470](../adr/470-search-provider-bing-pipeline.md), [implementation phases](../plan/search-provider-bing-implementation-phases.md).