# Lertiva ürün %100 (B6)

## Auth (test kullanıcı)

- Token: `b6-test-user` (`LERTIVAINT_MOCK_SERVER_TOKEN` smoke)
- Test: `lertiva-integration-http` → `b6_product_auth_test_user`

## Desktop round-trip

Zip → Arc graph → Page edit (kaydet stub):

```bash
cargo test -p lertiva-shell b6_lertiva_zip_arc_page_roundtrip
```

## Presign hata yolları

- Rust: `b6_presign_error_when_template_missing` (template yok → Err)
- UI: `integration-presign-banner` + `lertiva_production_gate` (`nav` dışı entegrasyon paneli)

```bash
bash scripts/run-lertiva-roundtrip-smoke.sh
node scripts/verify-cpf11-lertiva-integration.mjs
node scripts/verify-b6-lertiva-roundtrip.mjs
```
