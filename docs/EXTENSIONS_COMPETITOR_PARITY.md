# Uzantılar — rakip olgunluğu (C10)

Chrome Web Store **değil**; MV3 alt küme (`runtime`, `storage`, `tabs`) = ölçek C %100.

| API | Chrome karşılığı | Durum |
|-----|------------------|-------|
| `runtime` | yükleme olayı | ✓ |
| `storage.local` | persist | ✓ |
| `tabs` (read-only active) | sekme sorgu | ✓ |
| policy-list sideload | enterprise | ✓ |

**CPF-7:** `shell_extensions_parity_status` + 5 referans manifest id (`testdata/extensions/cpf7-reference-golden.json`).

**Kapanış:** `verify-c10-extensions-competitor.mjs` + `node scripts/verify-cpf7-extensions-mv3.mjs` + `c10_extensions_competitor_gate`
