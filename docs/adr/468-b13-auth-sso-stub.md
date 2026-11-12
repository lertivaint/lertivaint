# ADR-468 — B13 hesap / SSO hazırlık (stub)

## Durum

Kabul edildi — ürün B13 kapanışı için **opsiyonel auth stub**; üretim SSO sonraki faz.

## Karar

- Varsayılan **local-only** (`LERTIVAINT_SYNC_CLOUD` kapalı).
- `auth_stub_status()` → `provider: stub-oidc`, ADR referansı.
- Gerçek IdP entegrasyonu: OIDC authorization code + PKCE (Tauri deep link) — implementasyon yok, yalnızca sözleşme.

## Sonuçlar

- PWA/sync MVP hesap zorunlu tutmaz.
- Kurumsal SSO eklendiğinde aynı reading-list export/import korunur.
