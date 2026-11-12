# ADR-463: E9 web uyumluluk smoke

## Durum

Kabul — 2026-11-12

## Karar

1. `testdata/web-compat/fixtures.json` — 22 URL (public + internal + lertiva).
2. `lertiva_core::web_compat` — doğrulama + production gate.
3. `scripts/verify-e9-web-compat.mjs` + `web-compat.yml` workflow.
4. Release blocker: `WEB_COMPAT_PRODUCTION.md`.

## Doğrulama

```bash
node scripts/verify-e9-web-compat.mjs
```
