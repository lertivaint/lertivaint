# Lertiva entegrasyon — rakip derinliği %100 (ölçek D, C6)

Zip / Arc / Page **lertiva://** ürün hattı: scheme parse, integration HTTP Bearer + tenant, object store presign, masaüstü roundtrip.

| Alan | Durum | Kod |
|------|--------|-----|
| Zip / Arc / Page scheme | ✓ | `parse_lertiva_url` |
| Bearer `/v1/*` | ✓ | `guard::authorize` |
| Tenant header | ✓ | `X-Lertiva-Tenant` |
| Presign üretim | ✓ | `evaluate_lertiva_production_gate` |
| Roundtrip smoke | ✓ | `run-lertiva-roundtrip-smoke.sh` |
| Derinlik kapısı | ✓ | `c6_lertiva_depth_competitor_gate` |
| Explorer host | ✓ | `lertiva_integration_depth_host_status` |

```bash
node scripts/verify-c6-deepening-d100.mjs
```

**Ölçek C** (`verify-c6-lertiva-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
