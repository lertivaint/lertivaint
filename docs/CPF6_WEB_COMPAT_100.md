# CPF-6 Web uyumluluk — %100 program (R0–R6)

**Kontrat:** `cpf6-web-compat-v1` · **Baz çizgi:** `cpf6-web-compat-baseline-v1` (CPF-6R-0) · **Saha %100 plan:** [CPF6_WEB_COMPAT_FIELD_100_PLAN.md](CPF6_WEB_COMPAT_FIELD_100_PLAN.md) (`cpf6-web-compat-field-100-plan-v1`) · **Saha %100 signoff (WC-6):** `cpf6-web-compat-field-100-signoff-v1`

| Katman | Açıklama |
|--------|----------|
| C4 + CPF-6R-0…7 | Repo verify — fixture / WPT / golden smoke |
| Saha | `shell_web_compat_parity_status` → `field_tier`, `field_completeness_percent` |

**Operatör dosyası:** `~/Library/Application Support/lertivaint/cpf6-web-compat-status-last.json` (`shell_export_web_compat_parity_status_json`).

## Fazlar

| Faz | Dalga hedefi | İş | Verify |
|-----|--------------|-----|--------|
| **R0** | Baz çizgi | Field tier + saha rubrik + export JSON | `verify-cpf6-web-compat-r0-baseline.mjs` |
| **R1** | Dürüst UI | Ayarlar: tier/saha %, katalog, golden, üretim kapısı (tr/en) | `verify-cpf6-web-compat-r1-macos-ui.mjs` + `e2e/cpf6-web-compat-r1-macos-ui.spec.mjs` |
| **R2** | Golden smoke saha | Mac alt küme bundled renderer smoke + operatör JSON | `mac-explorer-cpf6-golden-field-smoke.sh` · `verify-cpf6-web-compat-r2-golden-field.mjs` |
| **R3** | WPT alt küme saha | Manifest + CI `wpt-subset-gate` + operatör JSON | `mac-explorer-cpf6-wpt-field-smoke.sh` · `verify-cpf6-web-compat-r3-wpt-field.mjs` |
| **R4** | Golden 50 saha | 50 URL katalog + alt küme bundled smoke | `mac-explorer-cpf6-golden-fifty-field-smoke.sh` · `verify-cpf6-web-compat-r4-golden-fifty-field.mjs` |
| **R5** | Kırılma raporu saha | Issue şablonu + operatör JSON | `mac-explorer-cpf6-breakage-field-smoke.sh` · `verify-cpf6-web-compat-r5-breakage-field.mjs` |
| **R6** | Program kapanış | R0–R5 saha bundle + CPF-6R-7 competitor | `mac-explorer-cpf6-web-compat-program-r6-signoff.sh` · `verify-cpf6-web-compat-r6-program-signoff.mjs` |

## R0 alanları (`shell_web_compat_parity_status`)

| Alan | Anlam |
|------|--------|
| `field_tier` | `beta_daily` \| `ci_matrix` \| `production_gate` \| `catalog_stub` |
| `field_completeness_percent` | Operatör rubrik 0–100 (~50–70 beta Intel) |
| `fixture_count` / `golden_live_url_count` | Katalog + alt küme |
| `production_gate_ready` | Strict env (`LERTIVAINT_WEB_COMPAT_STRICT=1` + ack) veya **WC-2** ayar açık (`production_web_compat_enabled`) |

**R2 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf6-golden-smoke-last.json` — varsayılan `CPF6_GOLDEN_FIELD_URL_LIMIT=3` (`mac-explorer-cpf6-golden-field-smoke.sh`). Tam matris: `mac-explorer-golden-url-smoke.sh`.

**R3 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf6-wpt-field-last.json` — varsayılan `CPF6_WPT_FIELD_TEST_LIMIT=5` (`mac-explorer-cpf6-wpt-field-smoke.sh`). Tam manifest seçimi: `CPF6_WPT_FIELD_FULL_LIMIT=1` (WC-3.2). Tam WPT koşusu değil; manifest + `verify-cpf6-wpt-subset.mjs` saha kaydı.

**R4 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf6-golden-fifty-field-last.json` — varsayılan `CPF6_GOLDEN_FIFTY_FIELD_URL_LIMIT=10` (`mac-explorer-cpf6-golden-fifty-field-smoke.sh`). Tam matris (WC-4.2): `CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT=1` veya `CPF6_GOLDEN_FIFTY_FIELD_URL_LIMIT=50`. Ağır tam koşu: `mac-explorer-golden-url-smoke.sh`.

**R5 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf6-breakage-field-last.json` — WC-5.2 saha signoff için `CPF6_BREAKAGE_REGRESSION_URL` (opsiyonel `CPF6_BREAKAGE_FIXTURE_ID`) (`mac-explorer-cpf6-breakage-field-smoke.sh`). Issue: `web-compat-regression.yml`.

**R6 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf6-web-compat-program-signoff-last.json` (`cpf6-web-compat-r6-program-v1`) — `mac-explorer-cpf6-web-compat-program-r6-signoff.sh` R0–R5 artefakt özetini yazar; competitor: `node scripts/verify-cpf6r7-program-signoff.mjs`.

**WC-6 (saha %100) operatör:** `bash scripts/mac-explorer-cpf6-web-compat-field-100-signoff.sh "/Applications/Lertivaint Explorer.app"` · dosya: `cpf6-web-compat-field-100-signoff-last.json` — macOS `field_completeness_percent` + `field_tier`; önce Explorer’da `shell_export_web_compat_parity_status_json` → `cpf6-web-compat-status-last.json`.

## Intel daily

**Kontrat:** `cpf6-intel-field-chain-v1` · **Tek komut (Mac dmg):**

```bash
bash scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Repo only (Linux/CI):

```bash
node scripts/verify-cpf6-web-compat.mjs
node scripts/verify-cpf6-intel-field-chain.mjs
```

Web Inspector:

```js
await window.__TAURI__.core.invoke('shell_export_web_compat_parity_status_json')
```

## Bağımlılık

CPF-5 sandbox saha yeşil → CPF-6 golden/WPT saha. C9 fixture tabanı → R0 katalog.