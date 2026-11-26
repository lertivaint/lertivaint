# Bing arama geliri — canlıya alma (F4 GATE)

**Ön koşul:** İmzalı Microsoft partner sözleşmesi, gerçek `PC` kodu, KVKK / gelir metni avukat onayı. Bu runbook **secret değerlerini** içermez.

İlişkili: [ADR-470](../adr/470-search-provider-bing-pipeline.md), [mutabakat](bing-reconciliation.md), [DEPLOY.md](../DEPLOY.md).

## 1. Secret ve ortam (yalnızca stable prod)

| Secret / env | Amaç |
|--------------|------|
| `LERTIVAINT_BING_PC` | Gerçek partner `PC=` (GitHub Actions deploy secret) |
| `LERTIVAINT_SEARCH_REVENUE_ENABLED` | `1` — gelir uygun dispatch sayımı |
| `LERTIVAINT_RELEASE_CHANNEL` | `stable` |
| `LERTIVAINT_SEARCH_DISPATCH_DAILY_CAP` | (opsiyonel) Fraud guard üst sınırı |

**Yasak:** Sahte `PC`, BETA/staging kanalında `SEARCH_REVENUE_ENABLED=1`.

## 2. Yayın öncesi kontrol listesi

1. `node scripts/verify-search-provider-f4-prep.mjs`
2. `node scripts/verify-search-provider-no-fake-pc.mjs`
3. Ayarlar → arama durumu: gelir modu **canlı**, PC **evet**
4. Overflow şeridi: canlı modda gelir uyarısı gizli (beklenen)
5. Hukuk: `shell-settings-search-revenue-disclosure-live` metni onaylı

## 3. İlk 30 gün (F4.3)

Haftalık:

1. `lertiva-search-metrics export` CSV
2. `node scripts/compare-bing-reconciliation.mjs` — Microsoft dosyası ile
3. Sapma > %2 ise incident kaydı + motor/env drift kontrolü

## 4. Geri alma

1. `LERTIVAINT_SEARCH_REVENUE_ENABLED=0` (veya secret kaldır)
2. Yeniden deploy / kullanıcı yeniden başlatması
3. UI gelir modu **kapalı** veya **hazırlık** döner; `PC=` URL’de kalabilir — partner runbook’a göre tamamen kaldırın

## 5. AB (F6.2)

`LERTIVAINT_REGION_ISO=DE` (ve diğer AB) için ilk açılışta seçim ekranı zorunludur. Canlı gelir açılmadan önce AB smoke: seçim → persist → yeniden başlatma.