# ADR-467: E13 Sync / PWA

## Durum

Kabul — 2026-11-12

## Karar

1. PWA: shell `manifest.webmanifest` + `service-worker.js` stub; opt-in kayıt UI’da.
2. Sync MVP: yerel okuma listesi (`lertiva-sync`); hesap opsiyonel, bulut `LERTIVAINT_SYNC_CLOUD`.
3. Gizlilik: varsayılan **local-only**.
4. Program **E13** kapanış doğrulaması: `verify-e13-sync-pwa.mjs`.

## Doğrulama

```bash
node scripts/verify-e13-sync-pwa.mjs
```
