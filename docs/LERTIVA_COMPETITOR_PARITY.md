# Lertiva entegrasyon — rakip olgunluğu (C6)

Rakip yok; ölçek C = üretim auth + tenant + Zip/Arc/Page roundtrip.

| Kapı | Durum |
|------|-------|
| Bearer auth `/v1/*` | ✓ `guard::authorize` |
| Tenant header (`X-Lertiva-Tenant`) | ✓ `tenant_authorized` |
| Desktop `lertiva://` roundtrip | ✓ `b6_lertiva_zip_arc_page_roundtrip` |
| Presign hata yolu | ✓ B6 tests |

**Kapanış:** `verify-c6-lertiva-competitor.mjs`
