# CPF-7 Uzantılar (MV3) — %100 program (R0–R6)

**Kontrat:** `cpf7-extensions-v1` · **Baz çizgi:** `cpf7-extensions-baseline-v1` (CPF-7 program R0) · **R6 kapanış:** `cpf7-extensions-r6-program-v1` · **Saha %100 plan:** [CPF7_EXTENSIONS_FIELD_100_PLAN.md](CPF7_EXTENSIONS_FIELD_100_PLAN.md) (`cpf7-extensions-field-100-plan-v1`)

| Katman | Açıklama |
|--------|----------|
| C4 + CPF-7R-0…7 | Repo verify — referans golden / runtime host / sideload |
| Saha | `shell_extensions_parity_status` → `field_tier`, `field_completeness_percent` |

**Operatör dosyası:** `~/Library/Application Support/lertivaint/cpf7-extensions-status-last.json` (`shell_export_extensions_parity_status_json`).

## Fazlar

| Faz | Dalga hedefi | İş | Verify |
|-----|--------------|-----|--------|
| **R0** | Baz çizgi | Field tier + saha rubrik + export JSON | `verify-cpf7-extensions-r0-baseline.mjs` |
| **R1** | Dürüst UI | Ayarlar: tier/saha %, golden/MV3/host/sideload (tr/en) | `verify-cpf7-extensions-r1-macos-ui.mjs` + `e2e/cpf7-extensions-r1-macos-ui.spec.mjs` |
| **R2** | Runtime host saha | B10 `run-extensions-product-smoke.sh` + operatör JSON | `mac-explorer-cpf7-runtime-host-field-smoke.sh` · `verify-cpf7-extensions-r2-runtime-host-field.mjs` |
| **R3** | Sideload saha | Issue şablonu + rules digest + operatör JSON | `mac-explorer-cpf7-sideload-field-smoke.sh` · `verify-cpf7-extensions-r3-sideload-field.mjs` |
| **R4** | Golden yeşil saha | 5 manifest smoke + operatör JSON | `mac-explorer-cpf7-golden-green-field-smoke.sh` · `verify-cpf7-extensions-r4-golden-green-field.mjs` |
| **R6** | Program kapanış | R0–R4 saha + CPF-7R-7 competitor | `mac-explorer-cpf7-extensions-program-r6-signoff.sh` · `verify-cpf7-extensions-r6-program-signoff.mjs` + `e2e/cpf7-extensions-r6-program-signoff.spec.mjs` |

## R0 alanları (`shell_extensions_parity_status`)

| Alan | Anlam |
|------|--------|
| `field_tier` | `beta_daily` \| `ci_matrix` \| `production_gate` \| `policy_stub` |
| `field_completeness_percent` | Operatör rubrik 0–100 (~45–75 beta Intel) |
| `mv3_api_subset_ready` | CPF-7 MVP API zemini |
| `production_gate_ready` | Strict env (`LERTIVAINT_EXTENSIONS_STRICT=1` + sideload ack) |

## Competitor zinciri

Program R0, competitor `verify-cpf7-extensions-mv3.mjs` ve `CPF7R-0…3` verify betiklerini değiştirmez; saha katmanı üstüne eklenir.

**R2 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf7-runtime-host-field-last.json` — `mac-explorer-cpf7-runtime-host-field-smoke.sh` (`.app` isteğe bağlı; ürün smoke her ortamda). Tam B10 ürün kapısı (EX-3.2): `CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE=1`.

**R3 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf7-sideload-field-last.json` — isteğe bağlı `CPF7_SIDELOAD_EXTENSION_ID` / `CPF7_SIDELOAD_RULES_SHA256`. Tam rules digest kaydı (EX-4.2): `CPF7_SIDELOAD_FIELD_RULES_DIGEST=1`.

**R4 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf7-golden-green-field-last.json` — `CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT` (varsayılan 5). Tam 5/5 matris (EX-5): `CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT=1`.

**R6 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf7-extensions-program-signoff-last.json` — R0–R4 saha artifact özetleri + `verify-cpf7r7-program-signoff.mjs` notu.

**EX-6 saha %100:** `cpf7-extensions-field-100-signoff-v1` · `~/Library/Application Support/lertivaint/cpf7-extensions-field-100-signoff-last.json` · `mac-explorer-cpf7-extensions-field-100-signoff.sh` · `CPF7_FIELD_MACOS_DAILY_MIN_PERCENT` (95) hedefi.

Zincir özeti: `node scripts/verify-cpf7-extensions.mjs` → EX-0 plan + R0 + R1 + EX-2…EX-6 + R2–R4 + `verify-cpf7-extensions-mv3.mjs` + R6 program signoff.

## Intel daily

**Kontrat:** `cpf7-intel-field-chain-v1` · **Tek komut (Mac dmg):**

```bash
bash scripts/mac-explorer-cpf7-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Repo only: `node scripts/verify-cpf7-extensions.mjs` + `node scripts/verify-cpf7-intel-field-chain.mjs`.