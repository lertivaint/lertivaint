# Sync / PWA — rakip olgunluğu (C13)

Chrome hesap sync + PWA install beklentisi: MVP **yerel-first** okuma listesi, export/import, offline shell, SSO stub.

| Alan | Chrome karşılığı | Durum |
|------|------------------|-------|
| Okuma listesi export/import | bookmarks sync | ✓ B13 |
| İki cihaz simülasyonu | round-trip | ✓ `simulate_two_profile_sync` |
| PWA manifest + SW | install prompt | ✓ panel + `pwa_install_status` |
| Auth stub | hesap | ✓ ADR 468 |

**CPF-9:** `shell_sync_pwa_parity_status` + round-trip fixture `testdata/sync/cpf9-roundtrip-fixture.json`.

**Kapanış:** `verify-c13-sync-competitor.mjs` + `node scripts/verify-cpf9-sync-pwa.mjs` + `c13_sync_competitor_gate`