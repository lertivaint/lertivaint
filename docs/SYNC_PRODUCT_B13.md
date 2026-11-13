# Sync / PWA ürün %100 (B13)

## Kapanış

| Madde | Kapı |
|-------|------|
| Yer imi sync (2 profil) | `simulate_two_profile_sync` + UI export/import; export öncesi kabuk yer imleri → okuma listesi |
| PWA install + offline | manifest, SW, `offline.html`, UI opt-in |
| Hesap SSO hazırlık | [adr/468-b13-auth-sso-stub.md](adr/468-b13-auth-sso-stub.md) |

## Doğrulama

```bash
bash scripts/run-sync-pwa-product-smoke.sh
node scripts/verify-b13-sync-mvp.mjs
```

E13: `node scripts/verify-e13-sync-pwa.mjs`.
