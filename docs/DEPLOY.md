# Deploy — ortam değişkenleri (Explorer masaüstü)

Özet: imzalı yayın ve günlük sürücü için **secret isimleri**. Değerler repoda veya bu belgede **yok** — GitHub Actions / Apple codesign ortamına enjekte edilir.

İlişkili: [DISTRIBUTION_PRODUCTION.md](DISTRIBUTION_PRODUCTION.md), [ADR-470](adr/470-search-provider-bing-pipeline.md), [search provider rollout](plan/search-provider-bing-rollout.md).

## Dağıtım / kanal

| Değişken | Amaç | Varsayılan / not |
|----------|------|------------------|
| `LERTIVAINT_RELEASE_CHANNEL` | `stable`, `beta`, `staging`, … | macOS bundle `LSEnvironment`; stable → varsayılan Bing motoru |
| `LERTIVAINT_UPDATER` | Otomatik güncelleme | `1` + endpoint gerekir |
| `LERTIVAINT_UPDATER_ENDPOINT` | HTTPS `updater.json` kökü | Secret |

## Arama pipeline (E7 / Bing)

| Değişken | Amaç | Varsayılan / not |
|----------|------|------------------|
| `LERTIVAINT_BING_PC` | Microsoft partner `PC=` kodu | **Production secret**; yoksa `FORM=LERTIVAINT` / `LERTIVAINT_NTP` |
| `LERTIVAINT_SEARCH_REVENUE_ENABLED` | Gelir sayımı kapısı | `0` / `false` BETA; `1` yalnızca F4 sonrası prod |
| `LERTIVAINT_SEARCH_DISPATCH_DAILY_CAP` | Günlük gelir-uygun dispatch üst sınırı (F4.5) | Opsiyonel; yoksa sınırsız |

**Güvenlik:** Sahte `PC` üretmeyin. Geliştirme ortamında gelir kapalı kalır.

F4 canlı adımları: [runbooks/bing-revenue-go-live.md](runbooks/bing-revenue-go-live.md). GitHub secret isimleri: [runbooks/bing-github-actions-secrets.md](runbooks/bing-github-actions-secrets.md).

## Mac günlük sürücü

`bash scripts/mac-explorer-apply-local-build.sh` isteğe bağlı `scripts/mac-explorer-daily-driver.env` dosyasını okur.

macOS `open -a` GUI sürecine ortam aktarmaz; arama env **doğrudan ikili** ile test edin:

```bash
export LERTIVAINT_RELEASE_CHANNEL=beta
export LERTIVAINT_SEARCH_REVENUE_ENABLED=0
"/Applications/Lertivaint Explorer.app/Contents/MacOS/explorer-desktop"
```

## Doğrulama

```bash
node scripts/verify-search-provider-bing-pipeline.mjs
node scripts/verify-search-provider-surface-parity.mjs
node scripts/verify-search-provider-no-fake-pc.mjs
node scripts/verify-search-provider-program.mjs
```