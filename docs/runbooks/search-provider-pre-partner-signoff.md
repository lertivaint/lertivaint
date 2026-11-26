# Bing arama pipeline — izin öncesi mühendislik signoff

Partner / hukuk GATE öncesi mühendislik kapanışı. **Canlı gelir yok.**

## Otomatik kapı

```bash
node scripts/verify-search-provider-program.mjs
```

CI: `npm run test` (program script dahil).

## İnsan checklist (hızlı)

| # | Madde | Kanıt |
|---|--------|--------|
| 1 | Omnibox + NTP aynı Bing URL | `verify-search-provider-surface-parity.mjs` |
| 2 | Gelir modu kapalı/staging UI | overflow + ayarlar durumu |
| 3 | Sahte PC yok | `verify-search-provider-no-fake-pc.mjs` |
| 4 | AB: seçim ekranı + DDG kilidi | `LERTIVAINT_REGION_ISO=DE` manuel |
| 5 | KVKK taslak (gelir iddiası yok) | `docs/legal/privacy-search-tr.md` — avukat bekler |

## GATE sonrası (sıra)

1. [bing-revenue-go-live.md](bing-revenue-go-live.md)
2. [bing-github-actions-secrets.md](bing-github-actions-secrets.md) değer enjekte
3. ADR-472 / F7 yalnızca F4 + 90 gün sonra

İlişkili: [implementation phases](../plan/search-provider-bing-implementation-phases.md).