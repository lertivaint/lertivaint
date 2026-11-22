# CPF-6 Web uyumluluk — saha %100 planı (WC-0…WC-6)

**Kontrat:** `cpf6-web-compat-field-100-plan-v1` · **Ölçüm:** `shell_web_compat_parity_status.field_completeness_percent` (`cpf6_field_completeness_percent`)

| Katman | Bugün (tipik günlük dmg) | Program (R0–R6) | Hedef |
|--------|--------------------------|-----------------|-------|
| Repo verify | ✓ | ~100% | koru |
| Saha / üretim | **~50–70** | R2–R6 sözleşme ✓ | **100%** |

Rubrik (max 100): katalog 30 + golden alt küme 20 + golden smoke 10 + WPT yüzeyi 10 + golden 50 10 + kırılma yüzeyi 10 + üretim kapısı 10.

## Başlangıç kırılımı

| Boyut | Saha % (yaklaşık) | Eksik |
|-------|-------------------|-------|
| Program R0–R6 + Intel zincir | ~95–100 (repo) | Günlük strict kapı kapalı |
| Golden live alt küme | ~60–70 | Tam dmg matris / sürekli golden |
| WPT alt küme saha | ~55–65 | Operatör tam koşu |
| Golden 50 | ~40–50 | `CPF6_GOLDEN_FIFTY_FIELD_URL_LIMIT` << 50 |
| Kırılma raporu | ~50 | Gerçek regresyon URL opsiyonel |
| Üretim kapısı (`production_gate`) | ~20–30 | `LERTIVAINT_WEB_COMPAT_STRICT=1` + ack |

**Günlük beta örnek (katalog + golden + UI, strict kapalı):** 20+10+10+0+0+10+10+0 = **60%**.

---

## WC-0 — Ölçüm + belge (bu dal)

| # | İş | Çıktı | Verify |
|---|-----|--------|--------|
| WC-0.1 | Bu plan + matris | `docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md` | `verify-cpf6-web-compat-field-100-plan.mjs` |
| WC-0.2 | `CPF6_WEB_COMPAT_100.md` plan referansı | operatör tek giriş | R0 baseline |
| WC-0.3 | `CODE_GAPS` güncel saha bandı | ~50–70% yazar | — |

**Kapanış WC-0:** plan kontratı yeşil.

---

## WC-1 — Tek komut saha zinciri ✓

| # | İş | Verify |
|---|-----|--------|
| WC-1.1 | `verify-cpf6-web-compat.mjs` → R0–R6 + C9 | `verify-cpf6-web-compat.mjs` |
| WC-1.2 | Intel operatör script aynı sırayı kullanır | `mac-explorer-cpf6-intel-field-signoff-smoke.sh` · `verify-cpf6-intel-field-chain.mjs` |

**Kontrat WC-1.2:** `cpf6-intel-field-chain-v1`

---

## WC-2 — Üretim kapısı günlük sürücüde ✓ kod

| # | İş | Durum |
|---|-----|--------|
| WC-2.1 | `production_web_compat_enabled` + `sync_production_web_compat_process_env` | ✓ |
| WC-2.2 | Ayarlar → Motor kutusu + varsayılan açık | ✓ |
| WC-2.3 | Export: `field_tier: production_gate`, `production_gate_ready: true` | saha |

**Kontrat:** `cpf6-web-compat-wc2-production-v1` · **Verify:** `verify-cpf6-web-compat-wc2-production-gate.mjs`

**Hedef saha:** ~70% → **~80%** (fixture geçerli + kapı açık). Kapalı: `LERTIVAINT_PRODUCTION_WEB_COMPAT=0` veya ayar kutusu.

---

## WC-3 — WPT alt küme üretim CI ✓ kod

| # | İş | Durum |
|---|-----|--------|
| WC-3.1 | `verify-cpf6-wpt-subset.mjs` + `web-compat.yml` `wpt-subset-gate` | ✓ |
| WC-3.2 | Operatör `cpf6-wpt-field-last.json` — varsayılan 5, tam manifest: `CPF6_WPT_FIELD_FULL_LIMIT=1` | saha |

**Kontrat:** `cpf6-web-compat-wc3-wpt-production-v1` · **Verify:** `verify-cpf6-web-compat-wc3-wpt-production-gate.mjs`

**Hedef saha:** ~80% → **~85%** (`settings_wpt_subset_surface_ready` + tam limit kaydı).

---

## WC-4 — Golden 50 tam matris ✓ kod

| # | İş | Durum |
|---|-----|--------|
| WC-4.1 | 50 URL katalog + `verify-cpf6r4-golden-fifty.mjs` | ✓ |
| WC-4.2 | Operatör tam matris: `CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT=1` veya `CPF6_GOLDEN_FIFTY_FIELD_URL_LIMIT=50` | saha |

**Kontrat:** `cpf6-web-compat-wc4-golden-fifty-production-v1` · **Verify:** `verify-cpf6-web-compat-wc4-golden-fifty-production-gate.mjs`

**Hedef saha:** ~85% → **~90%** (`golden_fifty_catalog_ready` + tam limit kaydı).

---

## WC-5 — Kırılma raporu saha ✓ kod

| # | İş | Durum |
|---|-----|--------|
| WC-5.1 | `web-compat-regression.yml` + `verify-cpf6r2-breakage-report.mjs` | ✓ |
| WC-5.2 | Operatör: `CPF6_BREAKAGE_REGRESSION_URL` (+ opsiyonel `CPF6_BREAKAGE_FIXTURE_ID`) → `cpf6-breakage-field-last.json` | saha |

**Kontrat:** `cpf6-web-compat-wc5-breakage-production-v1` · **Verify:** `verify-cpf6-web-compat-wc5-breakage-production-gate.mjs`

**Hedef saha:** ~90% → **~95%** (`settings_breakage_report_surface_ready` + gerçek regression URL kaydı).

---

## WC-6 — Çapraz platform saha %100 signoff ✓ kod

| # | İş | Durum |
|---|-----|--------|
| WC-6.1 | WC-0…WC-5 + R6/R7 program bundle repo | ✓ |
| WC-6.2 | Operatör: `field_completeness_percent` ≥ 95, `production_gate` | saha |

**Kontrat:** `cpf6-web-compat-field-100-signoff-v1` · **Verify:** `verify-cpf6-web-compat-wc6-field-100-signoff.mjs`

**Kapanış (saha / operatör):** `mac-explorer-cpf6-web-compat-field-100-signoff.sh` → `cpf6-web-compat-field-100-signoff-last.json`; önce `shell_export_web_compat_parity_status_json` → `cpf6-web-compat-status-last.json`.

---

## Sıra ve bağımlılık

```text
WC-0 (belge) → WC-1 (zincir) → WC-2 (gate) ║ WC-3 (WPT) ║ WC-4 (golden 50)
                              ↘ WC-5 (kırılma) ↙
                                        WC-6 (100 signoff)
```

## Operatör hızlı ölçüm

```js
await window.__TAURI__.core.invoke('shell_export_web_compat_parity_status_json')
```

```bash
node scripts/verify-cpf6-web-compat.mjs
bash scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```