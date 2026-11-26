# Bing arama — GitHub Actions secret sözleşmesi (F4.1 prep)

**Değer yok** — yalnızca isimler ve enjekte yüzeyi. Gerçek `PC` yalnızca partner GATE sonrası.

İlişkili: [DEPLOY.md](../DEPLOY.md), [bing-revenue-go-live.md](bing-revenue-go-live.md).

## Repository / environment secrets

| Secret adı | Ortam | Amaç |
|------------|-------|------|
| `LERTIVAINT_BING_PC` | GitHub **production** environment (veya org secret scoped prod) | Partner `PC=` — stable Explorer bundle / release job |
| `LERTIVAINT_SEARCH_REVENUE_ENABLED` | Aynı prod scope | `1` yalnızca F4 onayı sonrası |
| `LERTIVAINT_RELEASE_CHANNEL` | Prod release | `stable` (gelir kapısı ile uyumlu) |
| `LERTIVAINT_SEARCH_DISPATCH_DAILY_CAP` | Opsiyonel prod | Fraud üst sınırı |

**PR / CI:** Bu secret’lar **check** workflow’unda set edilmez. `verify-search-provider-program.mjs` repoda sahte PC aramaz.

## Release job beklentisi (operatör)

1. Prod deploy job’u bundle’a `LERTIVAINT_BING_PC` ve kanal env’lerini yalnızca F4 checklist tamamlanınca enjekte eder.
2. Staging/beta artifact’larında `LERTIVAINT_SEARCH_REVENUE_ENABLED` **0** kalır.
3. İlk prod ship sonrası `bing-revenue-go-live.md` §2 kontrol listesi.

## Doğrulama

```bash
node scripts/verify-search-provider-f4-prep.mjs
```