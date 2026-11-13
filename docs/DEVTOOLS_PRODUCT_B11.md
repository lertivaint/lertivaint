# DevTools ürün %100 (B11)

## Ürün kriterleri

| Madde | Durum |
|-------|--------|
| Kullanıcı ayarı (Explorer UI) ile port aç/kapa | `devtools-panel` → `set_devtools_user_enabled` |
| Güvenlik uyarısı + varsayılan kapalı | `DEVTOOLS.md` + onay kutusu zorunlu |
| Port açıkken health smoke | `devtools_health_check` (+ TCP probe) |
| UD7.3 — onay sonrası port + localhost bağlama satırı | `devtools-port` + `set_devtools_user_enabled(..., port)` |

## UI

Araç çubuğunda **DevTools** detayı: güvenlik onayı → inspector aç → **Uygula** / **Sağlık kontrolü**.

Ortam değişkenleri (`LERTIVAINT_DEVTOOLS_*`) ile aynı semantik; yeni renderer child `apply_remote_debugging_env` ile portu alır.

## Doğrulama

```bash
bash scripts/run-devtools-product-smoke.sh
node scripts/verify-b11-devtools-smoke.mjs
```

E11 tabanı: `node scripts/verify-e11-devtools.mjs`.
