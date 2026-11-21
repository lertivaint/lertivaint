# Uzantılar — rakip olgunluğu (C10)

Chrome Web Store **değil**; MV3 alt küme (`runtime`, `storage`, `tabs`) = ölçek C %100.

| API | Chrome karşılığı | Durum |
|-----|------------------|-------|
| `runtime` | yükleme olayı | ✓ |
| `storage.local` | persist | ✓ |
| `tabs` (read-only active) | sekme sorgu | ✓ |
| policy-list sideload | enterprise | ✓ |

**CPF-7:** `shell_extensions_parity_status` + 5 referans manifest id (`testdata/extensions/cpf7-reference-golden.json`).

**CPF-7R-0:** referans golden beşli + MV3 MVP API tabanı (`cpf7r0-catalog-v1`, settings motor satırı).

**CPF-7R-1:** `run-extensions-product-smoke.sh` (B10) + `extension_runtime_host_status` / sideload ack IPC (`cpf7r1-runtime-host-v1`).

**CPF-7R-2:** `verify_rules_digest` + sideload panel + issue şablonu (`cpf7r2-sideload-v1`, `docs/EXTENSIONS_SIDELOAD_SIGNATURE.md`).

**CPF-7R-3:** 5 referans manifest disk + `run-extensions-reference-golden-smoke.sh` (`cpf7r3-golden-green-v1`).

**CPF-7R-7:** CPF-7R-0…3 program kapanışı (`shell_cpf7r_program_parity_status`, `verify-cpf7r7-program-signoff.mjs`).

**Kapanış:** `verify-c10-extensions-competitor.mjs` + `node scripts/verify-cpf7r0-reference-catalog.mjs` + `node scripts/verify-cpf7r1-runtime-host-smoke.mjs` + `node scripts/verify-cpf7r2-sideload-signature.mjs` + `node scripts/verify-cpf7r3-golden-green.mjs` + `node scripts/verify-cpf7r7-program-signoff.mjs` + `node scripts/verify-cpf7-extensions-mv3.mjs` + `c10_extensions_competitor_gate`
