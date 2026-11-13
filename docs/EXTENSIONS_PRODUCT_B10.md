# Uzantılar ürün %100 (B10)

## MVP API (kodda)

`lertiva_extensions::MVP_API_IDS` → `runtime`, `storage.local`, `tabs.query`

Örnek uzantı: `extensions/builtin/mvp-smoke/` (imzalı payload + policy-list birlikte).

## E2E (CI)

```bash
bash scripts/run-extensions-product-smoke.sh
node scripts/verify-b10-extensions-mvp.mjs
```

- Yükleme + `storage` round-trip + `runtime` mesajı + `tabs` (kabukta aktif sekme; headless’te fixture)
- Bozuk `rules_sha256_hex` → yükleme reddi (`b10_rejects_corrupt_rules_signature`)

## Policy

`extensions/builtin/policy-list/` — E10. Public store kapalı (`store: false`).
