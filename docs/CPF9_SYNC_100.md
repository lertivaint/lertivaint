# CPF-9 Sync / PWA — %100 program (CPF-9R + saha)

**Kontrat:** `cpf9-sync-pwa-v1` · **Saha %100 plan:** [CPF9_SYNC_FIELD_100_PLAN.md](CPF9_SYNC_FIELD_100_PLAN.md) (`cpf9-sync-field-100-plan-v1`)

| Katman | Açıklama |
|--------|----------|
| CPF-9R-0…7 | Repo verify — roundtrip fixture / local-first / C13 |
| Saha (hedef) | `shell_sync_pwa_parity_status` → `field_tier`, `field_completeness_percent` (SP-2+) |

**Operatör export:** `~/Library/Application Support/lertivaint/cpf9-sync-status-last.json` (`shell_export_sync_pwa_parity_status_json`).

**SP-2 B13 saha:** `cpf9-sync-sp2-b13-production-v1` · kayıt `~/Library/Application Support/lertivaint/cpf9-b13-field-last.json` · tam round-trip için `CPF9_B13_FIELD_ROUNDTRIP_FULL=1`.

**SP-3 PWA saha:** `cpf9-sync-sp3-pwa-production-v1` · kayıt `~/Library/Application Support/lertivaint/cpf9-pwa-field-last.json` · tam install için `CPF9_PWA_FIELD_INSTALL_FULL=1`.

**SP-4 C13 saha:** `cpf9-sync-sp4-c13-production-v1` · kayıt `~/Library/Application Support/lertivaint/cpf9-c13-field-last.json` · tam bundle için `CPF9_C13_FIELD_COMPETITOR_FULL=1`.

**SP-5 üretim kapısı:** `cpf9-sync-sp5-production-gate-v1` · kayıt `~/Library/Application Support/lertivaint/cpf9-production-gate-field-last.json` · strict saha için `CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL=1` · env `LERTIVAINT_SYNC_PWA_STRICT=1`.

**SP-6 saha %100 signoff:** `cpf9-sync-field-100-signoff-v1` · kayıt `~/Library/Application Support/lertivaint/cpf9-sync-field-100-signoff-last.json` · verify `node scripts/verify-cpf9-sync-sp6-field-100-signoff.mjs` · operatör `bash scripts/mac-explorer-cpf9-sync-field-100-signoff.sh`.

## Verify zinciri

| İş | Script |
|----|--------|
| Program + SP-2 B13 + C13 | `node scripts/verify-cpf9-sync-pwa.mjs` |
| SP-2 üretim kapısı | `node scripts/verify-cpf9-sync-sp2-b13-production-gate.mjs` |
| SP-3 üretim kapısı | `node scripts/verify-cpf9-sync-sp3-pwa-production-gate.mjs` |
| SP-4 üretim kapısı | `node scripts/verify-cpf9-sync-sp4-c13-production-gate.mjs` |
| SP-5 üretim kapısı | `node scripts/verify-cpf9-sync-sp5-production-gate.mjs` |
| SP-6 saha %100 signoff | `node scripts/verify-cpf9-sync-sp6-field-100-signoff.mjs` |
| Competitor kapanış | `node scripts/verify-cpf9r7-program-signoff.mjs` |
| R1 macOS Ayarlar metni | `node scripts/verify-cpf9-sync-r1-macos-ui.mjs` |
| Saha planı | `node scripts/verify-cpf9-sync-field-100-plan.mjs` |
| Intel günlük | `bash scripts/mac-explorer-cpf9-intel-field-signoff-smoke.sh` |

**SP-1 kontrat:** `cpf9-intel-field-chain-v1` · **Verify:** `verify-cpf9-intel-field-chain.mjs`

Üretim notları: [SYNC_PWA_PRODUCTION.md](SYNC_PWA_PRODUCTION.md) · Competitor: [SYNC_COMPETITOR_PARITY.md](SYNC_COMPETITOR_PARITY.md).