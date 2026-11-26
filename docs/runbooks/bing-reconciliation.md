# Bing arama mutabakatı (ADR-470 F3)

**Amaç:** Microsoft / Yahoo partner raporu geldiğinde, Lertivaint’in **yerel aggregate** sayımlarıyla karşılaştırma.

**Gizlilik:** Günlük dosyalar **arama sorgusu içermez** — yalnızca provider, yüzey, gelir uygunluğu, kanal, bölge ve sayım.

## CSV şeması (Lertivaint export)

`lertiva-search-metrics export` çıktısı:

| Kolon | Açım |
|-------|------|
| `day_utc` | `YYYY-MM-DD` (UTC günü) |
| `provider` | `bing`, `duck_duck_go`, `default_host` |
| `surface` | `omnibox`, `new_tab`, `suggestion` |
| `revenue_eligible` | `true` / `false` |
| `channel` | release channel (`stable`, `beta`, …) |
| `region_iso` | ISO 3166-1 alpha-2 veya `XX` |
| `count` | o gün, o bucket için dispatch sayısı |

Partner dosyası farklı kolon adı kullanabilir; `scripts/compare-bing-reconciliation.mjs` **normalize** eder.

## Yerel dosya yolu

Varsayılan: `~/.config/lertivaint/metrics/search-dispatch-YYYY-MM-DD.json`  
Override: `LERTIVAINT_SEARCH_METRICS_DIR`

Kapatma: `LERTIVAINT_SEARCH_METRICS=1` (veya `true` / `off`)

Test günü sabitleme: `LERTIVAINT_SEARCH_METRICS_DAY_UTC=YYYY-MM-DD`  
Bölge: `LERTIVAINT_REGION_ISO=TR`

## Operatör adımları

1. İlgili UTC günleri için export:

   ```bash
   cargo run -p lertiva-shell --bin lertiva-search-metrics -- export --day 2026-11-26
   ```

2. Partner CSV’yi aynı gün filtresiyle kaydedin.

3. Karşılaştırma:

   ```bash
   node scripts/compare-bing-reconciliation.mjs \
     --client path/to/lertivaint-export.csv \
     --partner path/to/microsoft-report.csv
   ```

4. Çıkış `0` ve `delta: 0` ise bucket bazında tam eşleşme (fixture doğrulaması).

5. Eski dosyaları budama (varsayılan 90 gün):

   ```bash
   cargo run -p lertiva-shell --bin lertiva-search-metrics -- prune
   ```

## F4 sonrası

İlk 30 gün haftalık mutabakat; sapma &gt; %1 için `docs/adr/470-search-provider-bing-pipeline.md` escalation tablosu.

## Doğrulama

```bash
node scripts/verify-search-provider-metrics.mjs
```