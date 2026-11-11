# Entegrasyonlar

Lertiva ürün ailesi ile köprüler (Faz 4):

- **Lertiva Zip** — sıkıştırılmış arşivleri önizleme / açma
- **Lertica Arc** — yer imi ve ilişki grafı
- **Lertiva Page** — sayfa düzenleme ↔ gezgin

Her ürün için `integrations/<isim>/` altında ayrı adaptör paketi:

| Crate | Şema |
|-------|------|
| `lertiva-integration-zip` | `lertiva://zip/preview/<file>` |
| `lertiva-integration-arc` | `lertiva://arc/<route>` |
| `lertiva-integration-page` | `lertiva://page/edit?doc=` |
| `lertiva-integration-bootstrap` | `default_hub()` |

Kayıt yalnızca `lertiva-bridge::IntegrationHub` üzerinden.

Üretim HTTP: `docs/PRODUCTION_SERVICES.md`.
