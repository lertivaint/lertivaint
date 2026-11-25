# CPF-8 DevTools — %100 program (R0–R6)

**Kontrat:** `cpf8-devtools-v1` · **Baz çizgi:** `cpf8-devtools-baseline-v1` (CPF-8 program R0) · **Saha %100 plan:** [CPF8_DEVTOOLS_FIELD_100_PLAN.md](CPF8_DEVTOOLS_FIELD_100_PLAN.md) (`cpf8-devtools-field-100-plan-v1`)

| Katman | Açıklama |
|--------|----------|
| C4 + CPF-8R-0…7 | Repo verify — inspect fixture / B11 health / localhost gate |
| Saha | `shell_devtools_parity_status` → `field_tier`, `field_completeness_percent` |

**Operatör dosyası:** `~/Library/Application Support/lertivaint/cpf8-devtools-status-last.json` (`shell_export_devtools_parity_status_json`).

**Cursor Cloud Agent:** `shell_export_developer_cursor_bundle_json` → `explorer-developer-cursor-bundle-last.json` (parity % + verify komutları + bilinen sorunlar). Kabuk: ⌥⌘I → **Cursor**.

## Fazlar

| Faz | Dalga hedefi | İş | Verify |
|-----|--------------|-----|--------|
| **R0** | Baz çizgi | Field tier + saha rubrik + export JSON | `verify-cpf8-devtools-r0-baseline.mjs` |
| **R1** | Dürüst UI | Ayarlar: tier/saha %, inspect/secure/localhost (tr/en) | `verify-cpf8-devtools-r1-macos-ui.mjs` + `e2e/cpf8-devtools-r1-macos-ui.spec.mjs` |
| **R2** | B11 saha | `verify-b11-devtools-smoke.mjs` + operatör JSON | `mac-explorer-cpf8-b11-field-smoke.sh` · `verify-cpf8-devtools-r2-b11-field.mjs` |
| **R3** | E11 saha | `verify-e11-devtools.mjs` + inspect fixture probe | `mac-explorer-cpf8-e11-field-smoke.sh` · `verify-cpf8-devtools-r3-e11-field.mjs` |
| **R4** | C11 saha | `verify-c11-devtools-competitor.mjs` bundle | `mac-explorer-cpf8-c11-field-smoke.sh` · `verify-cpf8-devtools-r4-c11-field.mjs` |
| **R5** | Üretim kapısı | `gate_ready_localhost_opt_in` + strict env dokümanı | `mac-explorer-cpf8-production-gate-field-smoke.sh` · `verify-cpf8-devtools-r5-production-gate-field.mjs` |
| **R6** | Program kapanış | R0–R5 saha bundle + CPF-8R-7 | `mac-explorer-cpf8-devtools-program-r6-signoff.sh` · `verify-cpf8-devtools-r6-program-signoff.mjs` · `e2e/cpf8-devtools-r6-program-signoff.spec.mjs` |

**Kabuk CSP (R0):** Web Inspector açıkken Tauri `invoke` için `apps/explorer-desktop/src-tauri/tauri.conf.json` → `connect-src 'self' ipc: http://ipc.localhost` (bkz. [Tauri CSP](https://v2.tauri.app/security/csp/)).

## R0 alanları (`shell_devtools_parity_status`)

| Alan | Anlam |
|------|--------|
| `field_tier` | `beta_daily` \| `ci_matrix` \| `production_gate` \| `catalog_stub` |
| `field_completeness_percent` | Operatör rubrik 0–100 (~50–75 beta Intel) |
| `inspect_fixture_catalog_ready` | CPF-8R-0 DOM inspect fixture |
| `production_gate_ready` | Strict env (`LERTIVAINT_DEVTOOLS_STRICT=1` + UI ack + localhost) |
| `elements_engine_percent` | Chromium/CEF DOM motoru (ED-0: 100) |
| `elements_in_app_percent` | Gömülü sayfa Elements UX (ED-0: ~18) |
| `elements_competitor_ux_percent` | Rakip Elements bandı (ED-0: ~90 katalog ile) |
| `page_inspector_in_app_ready` | `shell_open_page_devtools` (ED-1) |
| `elements_dom_next_phase` | Sıradaki faz (`ED-1`) |

**Elements/DOM %100 plan:** [CPF8_ELEMENTS_DOM_100_PLAN.md](CPF8_ELEMENTS_DOM_100_PLAN.md) (`cpf8-elements-dom-100-plan-v1`).

## Competitor zinciri

Program R0, competitor `verify-cpf8-devtools.mjs` ve `CPF-8R-0…7` verify betiklerini değiştirmez; saha katmanı üstüne eklenir.

**R2 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf8-b11-field-last.json` — `mac-explorer-cpf8-b11-field-smoke.sh` (`.app` isteğe bağlı; B11 smoke her ortamda). Tam ürün kapısı (DT-2): `CPF8_B11_FIELD_PRODUCT_SMOKE=1`.

**R3 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf8-e11-field-last.json` — `mac-explorer-cpf8-e11-field-smoke.sh` (E11 + `testdata/devtools/cpf8-inspect-fixture.json` probe; `.app` isteğe bağlı). Tam fixture (DT-3): `CPF8_E11_FIELD_INSPECT_FULL=1`.

**R4 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf8-c11-field-last.json` — `mac-explorer-cpf8-c11-field-smoke.sh` (C11 competitor bundle; `.app` isteğe bağlı). Tam bundle (DT-4): `CPF8_C11_FIELD_COMPETITOR_FULL=1`.

**R5 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf8-production-gate-field-last.json` — `mac-explorer-cpf8-production-gate-field-smoke.sh` (`LERTIVAINT_DEVTOOLS_STRICT` dokümantasyonu + Rust gate testi). Tam strict (DT-5): `CPF8_PRODUCTION_GATE_FIELD_FULL=1`.

**R6 program kontratı:** `cpf8-devtools-r6-program-v1` — operatör dosyası `~/Library/Application Support/lertivaint/cpf8-devtools-program-signoff-last.json` (`mac-explorer-cpf8-devtools-program-r6-signoff.sh`); competitor: `verify-cpf8r7-program-signoff.mjs`.

**DT-6 saha %100:** `cpf8-devtools-field-100-signoff-v1` · `~/Library/Application Support/lertivaint/cpf8-devtools-field-100-signoff-last.json` · `mac-explorer-cpf8-devtools-field-100-signoff.sh` · `CPF8_FIELD_MACOS_DAILY_MIN_PERCENT` (95) hedefi.

**DT-6 terminal (GUI yok, rubrik 100):** `cpf8-devtools-field-100-terminal-v1` · `bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh` — headless `LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT=1` + `LERTIVAINT_DEVTOOLS_STRICT=1` (yerel `target/release/explorer-desktop` gerekir; dmg tipik ~%75).

Zincir özeti: `node scripts/verify-cpf8-devtools.mjs` → DT-0 plan + R0…R6 + DT-2…DT-6 + C11 + mevcut CPF-8R zinciri.

## Intel daily

**Kontrat:** `cpf8-intel-field-chain-v1` · **Tek komut (Mac dmg):**

```bash
bash scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Repo only: `node scripts/verify-cpf8-devtools.mjs` + `node scripts/verify-cpf8-intel-field-chain.mjs`.