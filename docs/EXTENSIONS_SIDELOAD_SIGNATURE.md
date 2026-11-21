# Uzantılar — sideload ve rules digest (CPF-7R-2)

**Sözleşme:** `cpf7r2-sideload-v1` (`CPF7R2_SIDELOAD_SIGNATURE_CONTRACT`).

## İmza / digest

Kurumsal policy-list ve MVP smoke paketleri `rules_sha256_hex` ile `verify_rules_digest` üzerinden doğrulanır (`lertiva-extensions::manifest`). Bozuk digest B10 testinde reddedilir (`b10_rejects_corrupt_rules_signature`).

## Shell UX

Ayarlar → özellikler → **Uzantılar**: policy listesi, sideload onay kutusu (`extensions-ack`), **Uygula** → `set_extensions_sideload_ack`. Onay sonrası `extension_runtime_host_status` satırı dolar.

## Kırılma raporu

GitHub issue şablonu: `.github/ISSUE_TEMPLATE/extensions-sideload-regression.yml`

**Kapanış:** `node scripts/verify-cpf7r2-sideload-signature.mjs` + `cargo test -p lertiva-shell cpf7r2_`