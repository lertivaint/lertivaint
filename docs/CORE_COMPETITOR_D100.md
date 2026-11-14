# Çekirdek — rakip derinliği %100 (ölçek D, C1)

Chrome/Firefox **çekirdek** referansı: IPC sürümleme, policy üretim yolu, perf bütçeleri, fuzz smoke.

| Alan | Durum | Kod |
|------|--------|-----|
| IPC sürüm + geri uyum | ✓ | `IpcEnvelope::protocol_version_supported` |
| IPC üretim decode | ✓ | `decode_json_bounded`, `MAX_IPC_JSON_BYTES` |
| CSP + mixed content | ✓ | `SitePolicy::default`, `PolicyGatedClient` |
| Connect-src HTTPS | ✓ | `production_connect_allowed` |
| Referrer / Permissions | ✓ | `ReferrerPolicy`, `PermissionsPolicy` |
| Perf bütçeleri | ✓ | `perf_budget::c1_perf_budget_competitor_gate` |
| Fuzz smoke | ✓ | `run-fuzz-smoke.sh` + policy matrix test |

```bash
node scripts/verify-c1-deepening-d100.mjs
```

**Ölçek C** (`verify-c1-core-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
