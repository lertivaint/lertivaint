# Kod eksikleri — faz faz plan (stretch durduruldu)

**Hedef:** Tablodaki **tüm boyutlar ürün anlamında %100** (program kapısı + merge sonrası derinlik). Stretch verify turları **kapalı** — bkz. [STRETCH_STATUS.md](STRETCH_STATUS.md).

İlgili: [MATURITY_PROGRAM_100.md](MATURITY_PROGRAM_100.md) · [COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md)

---

## Ürün %100 matrisi (tek kaynak)

| Boyut | `main` (yaklaşık) | Entegrasyonda **yaptık** (E*) | **Yapacağız** (net) | Delik / not |
|-------|-------------------|-------------------------------|---------------------|-------------|
| Rust çekirdek | ~90% | **E1** ✓ IPC, policy test, fuzz-smoke, clippy | **Kod Faz A0** merge + CI sürekli yeşil; **B1** coverage/fuzz genişletme | Merge sonrası ~0% |
| Kabuk | ~45% | **E2** ✓ omnibox→renderer, sekmeler, i18n/a11y | **B2** UX polish, E2E kullanım, sekme kalıcılığı prod | Verify var; polish = kod |
| Gerçek motor (CEF) | ~30% | **E3** ✓ bootstrap, OSR onpaint, texture yolu | **B3** üretim smoke, CEF binary matris CI, canlı site regresyon | Spike→ürün doğrulama |
| Sandbox | ~45–55% saha ([CPF5_SANDBOX_FIELD_100_PLAN](CPF5_SANDBOX_FIELD_100_PLAN.md)) | **E4** ✓ + **CPF-5 R0–R8 / SF-0…SF-6** repo ✓ | Günlük dmg: production sandbox + export + R8 signoff → saha ≥95% | Program kapıları tamam; operatör enforce/seatbelt |
| OSR → GPU → Tauri | ~35% | **E5** ✓ dma-buf/VK gate, `osr_production_gate` | **B5** donanım matrisi, perf budget, `e2e_wired` CI zorunlu | Kritik yol; merge şart |
| Lertiva Zip/Arc/Page | ~55% | **E6** ✓ prod server, `lertiva://`, presign | **B6** auth/tenant, desktop derin entegrasyon E2E | Rakipte yok |
| Dağıtım | ~55% | **E7** ✓ release CI, imza/updater/notarize gate | **B7** secrets + gerçek tag release (3 platform) | Operasyonel imza |
| Güvenlik SDL | ~70% | **E8** ✓ | **B8** otomatik audit ritmi, release checklist CI | ~%10 süreç → otomasyon |
| Web uyumluluk | ~50–70% saha ([CPF6_WEB_COMPAT_FIELD_100_PLAN](CPF6_WEB_COMPAT_FIELD_100_PLAN.md)) | **E9** ✓ + **CPF-6 R0–R6** program ✓ | **WC-2…WC-6** strict gate, golden 50, WPT/kırılma saha → %100 | Program %100; günlük strict kapalı |
| Uzantılar | ~90–100% saha ([CPF7_EXTENSIONS_FIELD_100_PLAN](CPF7_EXTENSIONS_FIELD_100_PLAN.md)) | **E10** ✓ + **CPF-7 R0–R6** + **EX-0…EX-6** repo ✓ | Günlük dmg: export + EX-6 signoff → saha ≥95% | Program kapıları tamam |
| DevTools | ~50–75% saha ([CPF8_DEVTOOLS_FIELD_100_PLAN](CPF8_DEVTOOLS_FIELD_100_PLAN.md)) | **E11** ✓ + **CPF-8 R0–R6** program ✓ | **DT-2…DT-6** saha üretim + signoff → %100 | Program kapıları; günlük strict kapalı |
| Elements/DOM rakip UX | motor 100% · in-app 100% ([CPF8_ELEMENTS_DOM_100_PLAN](CPF8_ELEMENTS_DOM_100_PLAN.md)) | **ED-0…ED-4** ✓ | strict signoff (DT-5) | `elements_dom_signoff_ready` |
| Page Console rakip UX | motor 100% · in-app 100% ([CPF8_PAGE_CONSOLE_100_PLAN](CPF8_PAGE_CONSOLE_100_PLAN.md)) | **CN-0…CN-4** ✓ | strict signoff (DT-5) | `console_signoff_ready` |
| Page Sources/breakpoint rakip UX | motor 100% · in-app 100% ([CPF8_PAGE_SOURCES_100_PLAN](CPF8_PAGE_SOURCES_100_PLAN.md)) | **SB-0…SB-4** ✓ | strict signoff (DT-5) | `sources_signoff_ready` |
| Page Network rakip UX | motor 100% hedef · in-app 100% ([CPF8_PAGE_NETWORK_100_PLAN](CPF8_PAGE_NETWORK_100_PLAN.md)) | **NW-0…NW-4** ✓ | strict signoff (DT-5) | `network_signoff_ready` |
| Perf/Memory/Lighthouse | motor ~58% · in-app/UX tavan 72% ([CPF8_PML_PARTIAL_PLAN](CPF8_PML_PARTIAL_PLAN.md)) | **PML-0…PML-4** ✓ | strict partial signoff | `pml_signoff_ready` · Lighthouse remote |
| Mobil | ~0% | **E12** ✓ `lertiva-mobile`, gate | **B12** Android/iOS **ürün** build + smoke (Tauri mobile) | Safari seviyesi değil; MVP %100 |
| Sync / PWA | ~0–25% saha ([CPF9_SYNC_FIELD_100_PLAN](CPF9_SYNC_FIELD_100_PLAN.md)) | **E13** ✓ + **CPF-9R** program ✓ | **SP-2…SP-6** round-trip/PWA/strict saha → %100 | Program verify; günlük strict kapalı |

**İki katman:**

- **Kod Faz A0 + A1–A13** — Epic kodu `main`’de; program `verify-e*` + matris **%100** (entegrasyon dalında hazır).
- **Kod Faz B1–B13** — Yukarıdaki “Yapacağız” sütunu; her boyutta **ürün delik = 0** kapanış kriteri + yeni/ genişletilmiş verify veya E2E.

```text
A0 (merge/CI) → A1…A13 (main’de epic) → B1…B13 (ürün %100, sırayla veya paralel kritik yol)
```

Stretch **Faz 414+** bu planda **yok** (donduruldu).

---

## Kod Faz A0 — `main`’e taşıma ve CI

| # | İş | Çıktı |
|---|-----|--------|
| A0.1 | [#477](https://github.com/lertivaint/lertivaint/pull/477) veya #464–#476 → `main` | Epic kodu reposunda |
| A0.2 | CI: `check`, `rust`, `web-compat`, fuzz-smoke yeşil | Merge blocker kalkar |
| A0.3 | `verify-maturity-matrix-100` + `verify-program-e1-e13` `main`’de | Program matrisi yeşil |
| A0.4 | [#537](https://github.com/lertivaint/lertivaint/pull/537) plan belgeleri `main`’de | Bu dosya kaynak |

---

## Kod Faz A1–A13 — Epic (merge ile gelir)

Her satır **entegrasyon dalında tamam**; `main` merge = **A fazı biter**.

| A | Epic | Doğrulama | A bitince program delik |
|---|------|-----------|-------------------------|
| A1 | E1 çekirdek | `verify-e1-core-hardening.mjs` | 0% |
| A2 | E2 kabuk | `verify-e2-shell.mjs` | 0% |
| A3 | E3 CEF | `verify-e3-engine.mjs` | 0% |
| A4 | E4 sandbox | `verify-e4-sandbox.mjs` | 0% |
| A5 | E5 OSR | `verify-e5-osr-production.mjs` | 0% |
| A6 | E6 Lertiva | `verify-e6-lertiva-integration.mjs` | 0% |
| A7 | E7 dağıtım | `verify-e7-distribution.mjs` | 0% |
| A8 | E8 SDL | `verify-e8-sdl.mjs` | 0% |
| A9 | E9 web | `verify-e9-web-compat.mjs` | 0% |
| A10 | E10 uzantı | `verify-e10-extensions.mjs` | 0% (program) |
| A11 | E11 DevTools | `verify-e11-devtools.mjs` | 0% (program) |
| A12 | E12 mobil | `verify-e12-mobile.mjs` | 0% (program) |
| A13 | E13 sync/PWA | `verify-e13-sync-pwa.mjs` | 0% (program) |

**Not:** A10–A13 program %100 = gate; **ürün %100** için B10–B13 zorunlu.

---

## Kod Faz B1–B13 — Ürün %100 (kod işi)

Her faz: **kapanış kriterleri** + **önerilen PR/epic** + **verify genişletmesi** (yeni `verify-b*` veya mevcut epic verify sıkılaştırma).

### B1 — Rust çekirdek (ürün)

- [x] Fuzz smoke **merge blocking** (Linux CI `fuzz-smoke`; Win/macOS B1.1)
- [x] IPC/policy regresyon: `run-fuzz-smoke.sh` + `verify-e1` zorunlu
- [x] `TEST_COVERAGE.md` + `lertiva-policy` ≥90% satır (`coverage-smoke` job)

**Kapanış:** `verify-b1-core-product.mjs` yeşil (+ operasyonel: 30 gün CI kırmızısız).

---

### B2 — Kabuk (ürün)

- [x] Omnibox/sekme **E2E** smoke: `b2_navigation_smoke` + `verify-b2-shell-e2e.mjs`
- [x] Sekme kalıcılığı varsayılan açık (`LERTIVAINT_SHELL_PERSIST=off` opt-out)
- [x] axe + checklist `docs/SHELL_UX_100.md` (klavye-only tur B2.1)

**Kapanış:** `verify-b2-shell-e2e.mjs` yeşil.

---

### B3 — CEF motor (ürün)

- [x] **CEF pin** + matris (`docs/CEF_BINARY_MATRIX.md`, Linux ilk)
- [x] `run-cef-production-smoke.sh` + fixture URL (`testdata/cef/production-smoke-urls.json`)
- [x] `cef-embed-error` → `nav-error-texture` (kabuk)

**Kapanış:** `verify-b3-cef-production-smoke.mjs` + E3 verify.

---

### B4 — Sandbox (ürün)

- [x] Linux: capability matrix **kod = doküman** (`b4_linux_matrix_matches_capabilities_doc`)
- [x] Seccomp: v0 `capability-only` etiket + `SANDBOX_SECCOMP_LINUX.md` (BPF = B4.1)
- [x] Win/macOS: `SANDBOX_PLATFORM_ROADMAP.md` stub gate + `platform_sandbox_phase()`
- [x] CPF-5 program R0–R6 + `shell_sandbox_parity_status` saha rubriği
- [ ] Saha %100: [CPF5_SANDBOX_FIELD_100_PLAN.md](CPF5_SANDBOX_FIELD_100_PLAN.md) SF-2…SF-6

**Kapanış:** `verify-b4-sandbox-linux-parity.mjs` + `verify-cpf5-sandbox-security.mjs` (R0–R6 zincir) + SF-6 operatör signoff.

---

### B5 — OSR → GPU (ürün)

- [x] CI job `osr-e2e-wired` + `run-osr-e2e-wired-smoke.sh` (GPU skip documented)
- [x] `OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS` + `check-perf-budget.mjs`
- [x] `docs/OSR_HARDWARE_MATRIX.md` R1/R2 verified

**Kapanış:** `verify-b5-osr-product.mjs` + E5 verify.

---

### B6 — Lertiva (ürün)

- [x] Auth: `b6_product_auth_test_user` + mock smoke
- [x] Desktop: `b6_lertiva_zip_arc_page_roundtrip` (Zip→Arc→Page)
- [x] Presign: `b6_presign_error_when_template_missing` + UI banner

**Kapanış:** `verify-b6-lertiva-roundtrip.mjs` + `run-lertiva-roundtrip-smoke.sh`.

---

### B7 — Dağıtım (ürün)

- [x] Linux release dry-run + `release.yml` `desktop-linux` / `workflow_dispatch`
- [x] Updater staging: `dry-run-updater-staging.mjs` + `staging` kanalı
- [x] Secrets dokümante; fake CI: minisign skip + `run-distribution-product-smoke.sh`

**Kapanış:** `verify-b7-distribution-product.mjs` + E7 verify.

---

### B8 — SDL (ürün)

- [x] CodeQL + dependency audit haftalık schedule
- [x] Major release threat model şablonu PR checklist’e bağlı

**Kapanış:** `verify-b8-sdl-product.mjs` + E8 verify.

---

### B9 — Web uyumluluk (ürün)

- [x] Fixture sayısı artışı (hedef: 50+, kategori etiketli)
- [x] `web-compat` workflow release candidate’te zorunlu
- [x] CEF güncellemesinde fixture regresyon prosedürü

**Kapanış:** `verify-b9-web-compat-product.mjs` + E9 verify (≥50).

---

### B10 — Uzantılar (ürün) — kritik delik

- [x] **Hedef API listesi** (ör. `storage`, `tabs`, `runtime` alt küme) `docs/EXTENSIONS_MVP100.md`
- [x] Policy-list + en az **1** örnek uzantı yükleme/çalıştırma E2E
- [x] Sideload imza: negatif test (bozuk imza reddedilir)

**Kapanış:** `verify-b10-extensions-mvp.mjs` — program E10 + MVP API listesi kodda.

---

### B11 — DevTools (ürün)

- [x] Kullanıcı ayarından DevTools port aç/kapa
- [x] Dokümante güvenlik uyarısı + varsayılan kapalı
- [x] Smoke: port açıkken health check

**Kapanış:** E11 verify + `verify-b11-devtools-smoke.mjs`.

---

### B12 — Mobil (ürün) — kritik delik

- [x] Android: debug APK build CI + smoke (emülatör veya static gate)
- [x] iOS: en az build gate (macOS runner) veya documented pipeline
- [x] Parite checklist `DESKTOP_PARITY.md` maddelerinin %80’i “done”

**Kapanış:** `verify-b12-mobile-ship-gate.mjs`.

---

### B13 — Sync / PWA (ürün) — kritik delik

- [x] Yer imi sync: iki profil/ cihaz simülasyonu (local-first → export/import minimum)
- [x] PWA: install prompt + offline shell sayfası kullanıcı testi
- [x] Hesap: opsiyonel auth stub veya SSO hazırlık ADR

**Kapanış:** E13 verify + `verify-b13-sync-mvp.mjs`.

---

## Önerilen sıra (kritik yol)

Önce **A0**, sonra ürün riskine göre B fazı:

1. **A0 → A5 (E5 OSR) → B5** — render yolu  
2. **A3 → B3** — CEF sahada  
3. **A2 → B2** — kullanılabilir kabuk  
4. **A10 → B10**, **A12 → B12**, **A13 → B13** — en büyük “tablo deliği”  
5. **A7 → B7**, kalan B1, B4, B6, B8, B9, B11

Paralel mümkün; **B10/B12/B13** aynı anda farklı dallarda.

---

## PR / dal politikası

| Tür | Dal örneği | Base |
|-----|------------|------|
| Plan | `cursor/code-gaps-faz-plan-7ba5` | entegrasyon / `main` |
| Epic merge | `cursor/program-e1-e13-integration-7ba5` | `main` |
| Ürün B*faz* | `cursor/b10-extensions-mvp-7ba5` | `main` (A0 sonrası) |

Stretch stack **#512–#536**: kapatılabilir; **ürün planına dahil değil**.

---

## Matris %100 (ürün) nasıl ölçülür?

[COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) güncellenecek: her satırda **Program %100** (A) ve **Ürün %100** (B) sütunları; B*k* tamamlanınca ürün delik **0%**.

Yeni aggregate (A0 sonrası eklenecek):

```bash
node scripts/verify-product-maturity-100.mjs   # B1–B13 izleme + B10/B5 iskelet dokümanları
```

Şimdilik: `verify-code-gaps-faz-plan.mjs` — bu belgenin varlığı ve B bölümleri.

---

## Kod Faz C1–C13 — rakip %100 (ölçek C)

B1–B13 sonrası Chrome/Firefox referansına göre kod sözleşmesi: [COMPETITOR_PARITY_100.md](COMPETITOR_PARITY_100.md) · `node scripts/verify-competitor-parity-100.mjs`

---

## Hemen sonraki adım

1. **Stack merge (sıra):** [#537](https://github.com/lertivaint/lertivaint/pull/537) plan → integration → [#477](https://github.com/lertivaint/lertivaint/pull/477) → `main` → [#538](https://github.com/lertivaint/lertivaint/pull/538) ürün B1–B13.  
2. CI yeşil + `auto-merge-cursor` (stack defer; billing uyarısı → re-run).  
3. `main` push → `deploy.yml` validate + staging/production matrix.
