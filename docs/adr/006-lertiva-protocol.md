# ADR-006: `lertiva://` entegrasyon protokolü

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Karar

1. Özel şema: `lertiva://<product>/<path>[?query]` — product → `BridgeCapability`.
2. Yalnızca `IntegrationHub` + kayıtlı handler; kapalı capability reddedilir.
3. Ürün adaptörleri `integrations/*`; kabuk `lertiva-shell` omnibox üzerinden çağırır.

## Ürünler (Faz 4 stub)

| Host | Capability | Örnek |
|------|------------|-------|
| `zip` | ZipPreview | `lertiva://zip/preview/a.zip` |
| `arc` | ArcBookmarks | `lertiva://arc/graph` |
| `page` | PageEditor | `lertiva://page/edit?doc=1` |

## Güvenlik

Handler’lar ağ yok, dosya I/O yok (stub). Üretimde sandbox + capability allowlist.
