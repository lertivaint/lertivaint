# Lertiva entegrasyon — rakip olgunluğu (C6)

Rakip yok; ölçek C = üretim auth + tenant + Zip/Arc/Page roundtrip.

| Kapı | Durum |
|------|-------|
| Bearer auth `/v1/*` | ✓ `guard::authorize` |
| Tenant header (`X-Lertiva-Tenant`) | ✓ `tenant_authorized` |
| Desktop `lertiva://` roundtrip | ✓ `b6_lertiva_zip_arc_page_roundtrip` |
| Presign hata yolu | ✓ B6 tests |

**CPF-11:** `shell_lertiva_parity_status` + Zip/Arc/Page fixture `testdata/lertiva/cpf11-roundtrip-fixture.json`.

**Kapanış:** `verify-c6-lertiva-competitor.mjs` + `node scripts/verify-cpf11-lertiva-integration.mjs`

**R1 macOS Ayarlar metni:** `node scripts/verify-cpf11-lertiva-r1-macos-ui.mjs`

**Intel günlük (CPF-10 sonrası):** `bash scripts/mac-explorer-cpf11-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"`

**Kontrat:** `cpf11-intel-field-chain-v1` · **Verify:** `node scripts/verify-cpf11-intel-field-chain.mjs` · **Repo kapısı:** `node scripts/verify-cpf11-intel-field-signoff.mjs`
