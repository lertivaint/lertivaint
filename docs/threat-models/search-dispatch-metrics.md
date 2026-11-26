# Threat model — arama dispatch metrikleri (ADR-470 F3)

**Kapsam:** `search_dispatch_metrics` günlük JSON + `lertiva-search-metrics` CLI.

## Varlıklar

| Varlık | Konum |
|--------|--------|
| Günlük aggregate | `LERTIVAINT_SEARCH_METRICS_DIR` veya `~/.config/.../metrics/` |
| Export CSV | operatör çıktısı |

## Bilinçli olarak kaydedilmeyen veri

- Arama sorgusu, URL query string, kullanıcı kimliği, sekme ID.

## Tehditler ve mitigasyon

| Tehdit | Etki | Mitigasyon |
|--------|------|------------|
| Disk sızıntısı (paylaşımlı makine) | Düşük sayım metadata | Kullanıcı profili altında XDG; 90 gün `prune` |
| Sahte sayım şişirme | Yanlış mutabakat | Yerel dosya; partner raporu otorite (F4) |
| `LERTIVAINT_SEARCH_METRICS=0` ile izleme | Operasyonel kör nokta | Varsayılan açık; runbook |
| Export CSV e-posta ile sızıntı | Kanal/ bölge metadata | Operatör eğitimi; KVKK metni F2-GATE |

## Doğrulama

- `cargo test -p lertiva-shell search_dispatch`
- `node scripts/verify-search-provider-metrics.mjs`