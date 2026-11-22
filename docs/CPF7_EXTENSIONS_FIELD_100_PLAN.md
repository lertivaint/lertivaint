# CPF-7 Uzantılar — saha %100 planı (EX-0…EX-6)

**Kontrat:** `cpf7-extensions-field-100-plan-v1` · **Ölçüm:** `shell_extensions_parity_status.field_completeness_percent` (`cpf7_field_completeness_percent`)

| Katman | Bugün (tipik günlük dmg) | Program (R0–R6) | Hedef |
|--------|--------------------------|-----------------|-------|
| Repo verify | ✓ | ~100% | koru |
| Saha / üretim | **~45–75** | R2–R6 sözleşme ✓ | **100%** |

Rubrik (max 100): referans golden 10 + MV3 API 10 + ürün smoke 10 + runtime host 10 + rules digest 10 + sideload panel 10 + golden 5 manifest 10 + üretim kapısı 10 (taban 15).

## Başlangıç kırılımı

| Boyut | Saha % (yaklaşık) | Eksik |
|-------|-------------------|-------|
| Program R0–R6 + Intel zincir | ~95–100 (repo) | Günlük `LERTIVAINT_EXTENSIONS_STRICT` kapalı |
| Runtime host saha | ~50–65 | B10 ürün smoke günlük |
| Sideload saha | ~45–55 | Gerçek extension id + rules digest kaydı |
| Golden yeşil 5/5 | ~55–70 | Tam manifest smoke |
| Üretim kapısı | ~15–25 | Strict + sideload ack |

**Günlük beta örnek (UI + katalog, strict kapalı):** 15+10+10+0+0+10+10+0 = **55%**.

---

## EX-0 — Ölçüm + belge (bu dal)

| # | İş | Çıktı | Verify |
|---|-----|--------|--------|
| EX-0.1 | Bu plan + matris | `docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md` | `verify-cpf7-extensions-field-100-plan.mjs` |
| EX-0.2 | `CPF7_EXTENSIONS_100.md` plan referansı | operatör tek giriş | R0 baseline |
| EX-0.3 | `CODE_GAPS` güncel saha bandı | ~45–75% yazar | — |

**Kapanış EX-0:** plan kontratı yeşil.

---

## EX-1 — Tek komut saha zinciri

| # | İş | Verify |
|---|-----|--------|
| EX-1.1 | `verify-cpf7-extensions.mjs` → R0–R6 + C10 | `verify-cpf7-extensions.mjs` |
| EX-1.2 | Intel operatör script aynı sırayı kullanır | `mac-explorer-cpf7-intel-field-signoff-smoke.sh` · `verify-cpf7-intel-field-chain.mjs` |

**Kontrat EX-1.2:** `cpf7-intel-field-chain-v1`

---

## EX-2 — Üretim kapısı günlük sürücüde

| # | İş | Hedef | Verify |
|---|-----|--------|--------|
| EX-2.1 | `production_extensions_enabled` + `sync_production_extensions_process_env` | ✓ | `verify-cpf7-extensions-ex2-production-gate.mjs` (`cpf7-extensions-ex2-production-v1`) |

**Hedef saha:** ~55% → **~65%** (`production_gate` tier).

---

## EX-3 — Runtime host saha ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| EX-3.1 | `check.yml` `extensions-product` + `run-extensions-product-smoke.sh` | ✓ | — |
| EX-3.2 | Operatör `cpf7-runtime-host-field-last.json` — tam ürün: `CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE=1` | saha | `verify-cpf7-extensions-ex3-runtime-host-production-gate.mjs` (`cpf7-extensions-ex3-runtime-host-production-v1`) |

**Hedef saha:** ~65% → **~75%** (`runtime_host_ipc_ready` + B10 ürün kaydı).

---

## EX-4 — Sideload saha ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| EX-4.1 | `extensions-sideload-regression.yml` + CPF7R-2 verify | ✓ | — |
| EX-4.2 | Operatör `cpf7-sideload-field-last.json` — tam digest: `CPF7_SIDELOAD_FIELD_RULES_DIGEST=1` (+ isteğe bağlı `CPF7_SIDELOAD_EXTENSION_ID` / `CPF7_SIDELOAD_RULES_SHA256`) | saha | `verify-cpf7-extensions-ex4-sideload-production-gate.mjs` (`cpf7-extensions-ex4-sideload-production-v1`) |

**Hedef saha:** ~75% → **~85%** (`rules_digest_gate_ready` + kayıtlı digest).

---

## EX-5 — Golden yeşil 5/5 tam matris ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| EX-5.1 | Operatör `cpf7-golden-green-field-last.json` — tam matris: `CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT=1` (veya `CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT=5`) | saha | `verify-cpf7-extensions-ex5-golden-green-production-gate.mjs` (`cpf7-extensions-ex5-golden-green-production-v1`) |

**Hedef saha:** ~85% → **~90%** (`golden_green_field_full` + 5/5 katalog).

---

## EX-6 — Çapraz platform saha %100 signoff ✓ kod

| # | İş | Durum |
|---|-----|--------|
| EX-6.1 | EX-0…EX-5 + R6/R7 program bundle repo | ✓ |
| EX-6.2 | Operatör: `field_completeness_percent` ≥ 95, `production_gate` | saha |

**Kontrat:** `cpf7-extensions-field-100-signoff-v1` · **Verify:** `verify-cpf7-extensions-ex6-field-100-signoff.mjs`

**Kapanış (saha / operatör):** `mac-explorer-cpf7-extensions-field-100-signoff.sh` → `cpf7-extensions-field-100-signoff-last.json`; önce `shell_export_extensions_parity_status_json` → `cpf7-extensions-status-last.json`.

---

## Sıra ve bağımlılık

```text
EX-0 (belge) → EX-1 (zincir) → EX-2 (gate) ║ EX-3 (host) ║ EX-4 (sideload)
                              ↘ EX-5 (golden 5) ↙
                                        EX-6 (100 signoff)
```

## Operatör hızlı ölçüm

```js
await window.__TAURI__.core.invoke('shell_export_extensions_parity_status_json')
```

```bash
node scripts/verify-cpf7-extensions.mjs
bash scripts/mac-explorer-cpf7-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```