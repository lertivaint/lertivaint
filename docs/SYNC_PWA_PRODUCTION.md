# Sync / PWA üretim (E13)

## PWA (CEF / shell)

```bash
export LERTIVAINT_PWA=1
export LERTIVAINT_PWA_ACK=1
```

UI: `manifest.webmanifest` + `service-worker.js`. Tarayıcıda opt-in: `localStorage.setItem("lertivaint-pwa-opt-in", "1")` sonra yenile.

## Okuma listesi (sync MVP)

Yerel bellek API: `lertiva_sync::add_reading_list_item` / `reading_list_items`. Tauri: `reading_list_add`, `reading_list_get`.

## Gizlilik — varsayılan yerel

Bulut sync **kapalı**; yalnızca açık onay ile:

```bash
export LERTIVAINT_SYNC_CLOUD=1   # hesap / sunucu entegrasyonu sonraki faz
```

Üretim gate: `LERTIVAINT_SYNC_PWA_STRICT=1` iken bulut kapalı olmalı (`local_only_default`).

Saha %100 plan: [CPF9_SYNC_FIELD_100_PLAN.md](CPF9_SYNC_FIELD_100_PLAN.md) · Özet: [CPF9_SYNC_100.md](CPF9_SYNC_100.md).

## Doğrulama

```bash
node scripts/verify-cpf9-sync-pwa.mjs
node scripts/verify-e13-sync-pwa.mjs
node scripts/verify-b13-sync-mvp.mjs
```

Ürün B13: [SYNC_PRODUCT_B13.md](SYNC_PRODUCT_B13.md).
