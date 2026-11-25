# CPF-8 DevTools — saha %100 planı (DT-0…DT-6)

**Kontrat:** `cpf8-devtools-field-100-plan-v1` · **Ölçüm:** `shell_devtools_parity_status.field_completeness_percent` (`cpf8_field_completeness_percent`)

**Elements/DOM rakip UX:** [CPF8_ELEMENTS_DOM_100_PLAN.md](CPF8_ELEMENTS_DOM_100_PLAN.md) (`cpf8-elements-dom-100-plan-v1`, ED-0…ED-4).

| Katman | Bugün (tipik günlük dmg) | Program (R0–R6) | Hedef |
|--------|--------------------------|-----------------|-------|
| Repo verify | ✓ | ~100% | koru |
| Saha / üretim | **~50–75** | R2–R6 sözleşme ✓ | **100%** |

Rubrik (max 100): inspect katalog 10 + güvenli varsayılan 10 + C11 fixture 10 + ayarlar yüzeyi 10 + kapalıyken güvenli 15 + üretim kapısı 15 (taban 20).

## Başlangıç kırılımı

| Boyut | Saha % (yaklaşık) | Eksik |
|-------|-------------------|-------|
| Program R0–R6 + Intel zincir | ~95–100 (repo) | Günlük `LERTIVAINT_DEVTOOLS_STRICT` kapalı |
| B11 health saha | ~45–60 | Canlı Explorer attach smoke |
| E11 inspect fixture | ~50–65 | Operatör fixture probe kaydı |
| C11 competitor bundle | ~50–60 | Tam C11 zincir günlük |
| Üretim kapısı | ~15–25 | Strict + UI ack + localhost |

**Günlük beta örnek (katalog + UI, strict kapalı):** 20+10+10+10+10+15+0 = **75%** (üst sınır ~90).

---

## DT-0 — Ölçüm + belge (bu dal)

| # | İş | Çıktı | Verify |
|---|-----|--------|--------|
| DT-0.1 | Bu plan + matris | `docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md` | `verify-cpf8-devtools-field-100-plan.mjs` |
| DT-0.2 | `CPF8_DEVTOOLS_100.md` plan referansı | operatör tek giriş | R0 baseline |
| DT-0.3 | `CODE_GAPS` güncel saha bandı | ~50–75% yazar | — |

**Kapanış DT-0:** plan kontratı yeşil.

### DT-0.4 — Operatör hızlı ölçüm (kabuk)

| Yüzey | Eylem | Çıktı |
|-------|--------|--------|
| Akıcılık diag (⌥⌘F) | **DevTools saha %** | `cpf8-devtools-status-last.json` + `field_completeness_percent` |
| Ayarlar → motor satırı | `devtools-technical` | `strict` / `gate` / `field=` bitleri (DT-5 strict için `LERTIVAINT_DEVTOOLS_STRICT=1`) |
| Developer hub | Yenile | parity gap listesi (CPF-3…9 %) |

---

## DT-1 — Tek komut saha zinciri

| # | İş | Verify |
|---|-----|--------|
| DT-1.1 | `verify-cpf8-devtools.mjs` → R0–R6 + C11 | `verify-cpf8-devtools.mjs` |
| DT-1.2 | Intel operatör script aynı sırayı kullanır | `mac-explorer-cpf8-intel-field-signoff-smoke.sh` · `verify-cpf8-intel-field-chain.mjs` |
| DT-1.3 | Tek kabuk: repo zincir + isteğe bağlı Mac smokes | `mac-explorer-cpf8-dt1-devtools-chain.sh` · `verify-cpf8-devtools-dt1-chain.mjs` |

**Kontrat DT-1.2:** `cpf8-intel-field-chain-v1` · **DT-1.3:** `cpf8-devtools-dt1-chain-v1`

```bash
# Repo (her platform)
bash scripts/mac-explorer-cpf8-dt1-devtools-chain.sh

# Mac dmg yüklü — DT-1.1 + DT-1.2 saha smokes
bash scripts/mac-explorer-cpf8-dt1-devtools-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

---

## DT-2 — B11 saha üretim doğrulaması ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| DT-2.1 | `run-devtools-product-smoke.sh` + operatör JSON; tam ürün: `CPF8_B11_FIELD_PRODUCT_SMOKE=1` | saha | `verify-cpf8-devtools-dt2-b11-production-gate.mjs` (`cpf8-devtools-dt2-b11-production-v1`) |
| DT-2.2 | Tek komut: repo DT-2.1 + Mac B11 kaydı | saha | `mac-explorer-cpf8-dt2-b11-chain.sh` · `verify-cpf8-devtools-dt2-chain.mjs` |

**Kontrat DT-2.2:** `cpf8-devtools-dt2-chain-v1`

```bash
bash scripts/mac-explorer-cpf8-dt2-b11-chain.sh
CPF8_B11_FIELD_PRODUCT_SMOKE=1 bash scripts/mac-explorer-cpf8-dt2-b11-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

Kabuk: Ayarlar → DevTools → **Sağlık kontrolü** (B11 TCP); motor satırı `b11=1` (DT-2 saha hazır katalog).

**Hedef saha:** ~65% → **~80%** (`b11_product_smoke_field_full` + `devtools-product` CI).

---

## DT-3 — E11 inspect fixture saha ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| DT-3.1 | Operatör `cpf8-e11-field-last.json` — tam fixture: `CPF8_E11_FIELD_INSPECT_FULL=1` | saha | `verify-cpf8-devtools-dt3-e11-production-gate.mjs` (`cpf8-devtools-dt3-e11-production-v1`) |
| DT-3.2 | Tek komut: repo DT-3.1 + Mac E11 kaydı | saha | `mac-explorer-cpf8-dt3-e11-chain.sh` · `verify-cpf8-devtools-dt3-chain.mjs` |

**Kontrat DT-3.2:** `cpf8-devtools-dt3-chain-v1`

```bash
bash scripts/mac-explorer-cpf8-dt3-e11-chain.sh
CPF8_E11_FIELD_INSPECT_FULL=1 bash scripts/mac-explorer-cpf8-dt3-e11-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

Motor satırı `e11=1` = inspect katalog + güvenli varsayılan (DT-3 floor); Chrome inspect için `testdata/devtools/cpf8-inspect-fixture.json` URL + port 9222.

**Hedef saha:** ~80% → **~85%** (`inspect_fixture_field_full` + `expected_title_substring`).

---

## DT-4 — C11 competitor saha ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| DT-4.1 | Operatör `cpf8-c11-field-last.json` — tam bundle: `CPF8_C11_FIELD_COMPETITOR_FULL=1` | saha | `verify-cpf8-devtools-dt4-c11-production-gate.mjs` (`cpf8-devtools-dt4-c11-production-v1`) |
| DT-4.2 | Tek komut: repo DT-4.1 + Mac C11 kaydı | saha | `mac-explorer-cpf8-dt4-c11-chain.sh` · `verify-cpf8-devtools-dt4-chain.mjs` |

**Kontrat DT-4.2:** `cpf8-devtools-dt4-chain-v1`

```bash
bash scripts/mac-explorer-cpf8-dt4-c11-chain.sh
CPF8_C11_FIELD_COMPETITOR_FULL=1 bash scripts/mac-explorer-cpf8-dt4-c11-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

Motor satırı `c11=1` = C11 fixture floor + ayarlar motor yüzeyi; tam bundle B11 + PF11B (`verify-c11-devtools-competitor.mjs`).

**Hedef saha:** ~85% → **~88%** (`c11_competitor_field_full` + B11/PF11B bundle).

---

## DT-5 — Üretim kapısı günlük sürücüde ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| DT-5.1 | Operatör `cpf8-production-gate-field-last.json` — tam strict: `CPF8_PRODUCTION_GATE_FIELD_FULL=1` (`LERTIVAINT_DEVTOOLS_STRICT=1`) | saha | `verify-cpf8-devtools-dt5-production-gate.mjs` (`cpf8-devtools-dt5-production-gate-v1`) |
| DT-5.2 | Tek komut: repo DT-5.1 + Mac R5 kaydı | saha | `mac-explorer-cpf8-dt5-production-gate-chain.sh` · `verify-cpf8-devtools-dt5-chain.mjs` |

**Kontrat DT-5.2:** `cpf8-devtools-dt5-chain-v1`

```bash
bash scripts/mac-explorer-cpf8-dt5-production-gate-chain.sh
CPF8_PRODUCTION_GATE_FIELD_FULL=1 bash scripts/mac-explorer-cpf8-dt5-production-gate-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

Motor satırı `dt5=1` = üretim kapısı + localhost + kapalı varsayılan güvenli; tam strict için `LERTIVAINT_DEVTOOLS_STRICT=1` ile başlatın (`strict=1` + `gate=1`).

**Hedef saha:** ~88% → **~95%** (`production_gate_field_full` + Rust `gate_ready_localhost_opt_in`).

---

## DT-6 — Çapraz platform saha %100 signoff ✓ kod

| # | İş | Durum | Verify |
|---|-----|--------|--------|
| DT-6.1 | R6 + DT-0…DT-5 zincir + mock smoke | ✓ repo | `verify-cpf8-devtools-dt6-field-100-signoff.mjs` (`cpf8-devtools-field-100-signoff-v1`) |
| DT-6.2 | Operatör: `field_completeness_percent` ≥ 95 (`cpf8-devtools-field-100-signoff-last.json`) | saha | `mac-explorer-cpf8-devtools-field-100-signoff.sh` |
| DT-6.3 | Tek komut: DT-2…DT-5 kontrat + DT-6.1 + isteğe bağlı DT-6.2 | saha | `mac-explorer-cpf8-dt6-field-100-chain.sh` · `verify-cpf8-devtools-dt6-chain.mjs` |

**Kontrat DT-6.3:** `cpf8-devtools-dt6-chain-v1`

```bash
bash scripts/mac-explorer-cpf8-dt6-field-100-chain.sh
bash scripts/mac-explorer-cpf8-dt6-field-100-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

### DT-6.4 — Tek komut terminal %100 (Intel saha, GUI yok)

| # | İş | Verify |
|---|-----|--------|
| DT-6.4 | Headless strict export + DT-2…DT-5 smokes + signoff | `mac-explorer-cpf8-devtools-field-100-terminal.sh` (`cpf8-devtools-field-100-terminal-v1`) |

**Kontrat:** `cpf8-devtools-field-100-terminal-v1` · headless: `LERTIVAINT_CPF8_DEVTOOLS_FIELD_EXPORT=1` + `LERTIVAINT_DEVTOOLS_STRICT=1`

```bash
# Önce yerel binary (dmg ~%75):
#   eval "$(bash scripts/mac-explorer-build-headless-export-binary.sh)"
bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh
bash scripts/mac-explorer-intel-paste-report.sh --refresh --devtools
```

Motor satırı `dt6=1` = DT-2…DT-5 floor bitleri + `field>=95` (`CPF8_FIELD_MACOS_DAILY_MIN_PERCENT` ile hizalı).

**Hedef saha:** operatör rubrik ~95+ (günlük tavan ~90; strict + export ile ölçüm).

---

## Sıra ve bağımlılık

```text
DT-0 (belge) → DT-1 (zincir) → DT-2 (B11) ║ DT-3 (E11) ║ DT-4 (C11)
                              ↘ DT-5 (strict gate) ↙
                                        DT-6 (100 signoff)
```

## Operatör hızlı ölçüm

```js
await window.__TAURI__.core.invoke('shell_export_devtools_parity_status_json')
```

```bash
node scripts/verify-cpf8-devtools.mjs
bash scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```