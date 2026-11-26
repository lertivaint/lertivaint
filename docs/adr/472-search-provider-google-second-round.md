# ADR-472: Arama geliri — Google ikinci tur (F7, GATE)

## Durum

Taslak — **F4 Bing canlı + 90 gün temiz trafik** olmadan uygulanmaz.

## Bağlam

ADR-470 Bing pipeline F4’te canlı gelir açar. İkinci tur (Google veya bölgesel alternatif) ayrı sözleşme ve ayrı `PC`/parametre seti gerektirir.

## Karar (önceden kilitlenmiş)

1. **Sıra:** Bing F4 stabil mutabakat → 90 gün → Google başvuru.
2. **Kod:** `SearchEngine` genişlemesi yalnızca sözleşme + exhibit onayından sonra; önceden stub yok.
3. **UI:** Aynı `search_provider` / region policy API’si; Google için ayrı `evaluate_search_revenue_mode` dalı (ADR eki ile).
4. **Hukuk:** Ayrı KVKK eki; Bing metnini kopyalamayın.

## Kapı listesi

| # | Koşul |
|---|--------|
| G1 | F4.1–F4.3 tamamlandı (PC, revenue on, 30 gün mutabakat) |
| G2 | Fraud / cap metrikleri yeşil |
| G3 | AB F6.2 choice ekranı prod smoke |
| G4 | Google exhibit + `PC` (veya eşdeğer) imzalı |

## İlk mühendislik adımı (GATE sonrası)

- ADR-472 exhibit v1 + `docs/partner/google-*` paketi (F3b Bing şablonu ile paralel)
- `verify-search-provider-f7-plan.mjs` (yalnızca doküman sözleşmesi)

İlişkili: [ADR-470](./470-search-provider-bing-pipeline.md), [faz planı](../plan/search-provider-bing-implementation-phases.md).