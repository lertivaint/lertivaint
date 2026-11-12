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
| Sandbox | ~25% | **E4** ✓ supervisor, threat v2, capability matrix | **B4** Linux sıkılaştırma; Win/macOS sandbox yol haritası + ilk gate | v2 hedefi merge’te |
| OSR → GPU → Tauri | ~35% | **E5** ✓ dma-buf/VK gate, `osr_production_gate` | **B5** donanım matrisi, perf budget, `e2e_wired` CI zorunlu | Kritik yol; merge şart |
| Lertiva Zip/Arc/Page | ~55% | **E6** ✓ prod server, `lertiva://`, presign | **B6** auth/tenant, desktop derin entegrasyon E2E | Rakipte yok |
| Dağıtım | ~55% | **E7** ✓ release CI, imza/updater/notarize gate | **B7** secrets + gerçek tag release (3 platform) | Operasyonel imza |
| Güvenlik SDL | ~70% | **E8** ✓ | **B8** otomatik audit ritmi, release checklist CI | ~%10 süreç → otomasyon |
| Web uyumluluk | ~5% (CEF program) | **E9** ✓ fixtures + verify (kendi motor yok) | **B9** fixture genişletme, isteğe bağlı canlı smoke; CEF pin politika | Bilinçli: motor = CEF |
| Uzantılar | ~0% | **E10** ✓ manifest, crate, policy-list | **B10** MV3 **alt küme** (hedef listesi) veya kurumsal-only derin API | Store derinliği = B10 |
| DevTools | ~5–15% | **E11** ✓ gate + doküman | **B11** CEF DevTools UX (port, opt-in UI, güvenlik) | ≠ tam Chromium UI ama %100 hedef tanımı |
| Mobil | ~0% | **E12** ✓ `lertiva-mobile`, gate | **B12** Android/iOS **ürün** build + smoke (Tauri mobile) | Safari seviyesi değil; MVP %100 |
| Sync / PWA | ~0–10% | **E13** ✓ sync crate, PWA verify | **B13** hesap + yer imi sync MVP, offline PWA install | Rakip %100 değil; **bizim** %100 |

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

- [ ] Fuzz smoke **merge blocking** tüm platformlarda
- [ ] IPC/policy regresyon: minimum entegrasyon test seti CI’da zorunlu
- [ ] `TEST_COVERAGE.md` eşiği → en az bir modül için ölçülen coverage job (başlangıç eşik dokümante)

**Kapanış:** B1 verify script yeşil + 30 gün CI kırmızısız.

---

### B2 — Kabuk (ürün)

- [ ] Omnibox/sekme **E2E** (headless veya smoke): aç, navigate HTTPS, kapat, yenile
- [ ] Sekme durumu varsayılan kalıcılık (kullanıcı opt-out)
- [ ] axe + klavye-only smoke checklist `docs/SHELL_UX_100.md`

**Kapanış:** `verify-e2-shell` + yeni `verify-b2-shell-e2e.mjs` (eklenecek).

---

### B3 — CEF motor (ürün)

- [ ] Staging/prod profilde **CEF sürüm pin** + matris (Linux ilk)
- [ ] `osr-e2e` nightly veya PR path smoke: gerçek `about:blank` + 1 harici fixture URL (mock veya allowlist)
- [ ] Texture yolu: Tauri’de başarısızlıkta kullanıcı görünür hata (E2 ile)

**Kapanış:** `verify-b3-cef-production-smoke.mjs` + E3 verify.

---

### B4 — Sandbox (ürün)

- [ ] Linux: seccomp/capability matrix **uygulama = doküman** diff kapalı
- [ ] Win/macOS: ADR ile MVP zaman çizelgesi **değil** — en az bir platformda ek gate stub + test

**Kapanış:** threat model v2 checklist CI’da; `verify-b4-sandbox-linux-parity.mjs`.

---

### B5 — OSR → GPU (ürün)

- [ ] CI’da `e2e_wired` profil job (GPU yoksa skip documented, GPU runner’da zorunlu)
- [ ] Perf budget: frame latency üst sınır `check-perf-budget.mjs` genişletme
- [ ] dma-buf/VK: bir referans donanım listesi `docs/OSR_HARDWARE_MATRIX.md`

**Kapanış:** E5 verify + donanım matris dokümanı güncel.

---

### B6 — Lertiva (ürün)

- [ ] Production server: auth akışı E2E (test kullanıcı)
- [ ] Desktop: Zip aç → Arc düzenle → kaydet round-trip
- [ ] Presign: hata yolları UI’da

**Kapanış:** integration smoke + `verify-b6-lertiva-roundtrip.mjs`.

---

### B7 — Dağıtım (ürün)

- [ ] İmzalı artefakt **bir** tag release (Linux min; Win/Mac matrix job yeşil veya documented manual)
- [ ] Updater: staging kanalı dry-run
- [ ] Secrets: repo secrets dokümante, CI’da fake/imza test

**Kapanış:** release workflow manuel tetik kanıtı + E7 verify.

---

### B8 — SDL (ürün)

- [ ] CodeQL + dependency audit haftalık schedule
- [ ] Major release threat model şablonu PR checklist’e bağlı

**Kapanış:** workflow schedule yeşil; E8 verify.

---

### B9 — Web uyumluluk (ürün)

- [ ] Fixture sayısı artışı (hedef: 50+, kategori etiketli)
- [ ] `web-compat` workflow release candidate’te zorunlu
- [ ] CEF güncellemesinde fixture regresyon prosedürü

**Kapanış:** E9 verify eşikleri güncel; doc `WEB_COMPAT_PRODUCTION.md` “ürün %100” bölümü.

---

### B10 — Uzantılar (ürün) — kritik delik

- [ ] **Hedef API listesi** (ör. `storage`, `tabs`, `runtime` alt küme) `docs/EXTENSIONS_MVP100.md`
- [ ] Policy-list + en az **1** örnek uzantı yükleme/çalıştırma E2E
- [ ] Sideload imza: negatif test (bozuk imza reddedilir)

**Kapanış:** `verify-b10-extensions-mvp.mjs` — program E10 + MVP API listesi kodda.

---

### B11 — DevTools (ürün)

- [ ] Kullanıcı ayarından DevTools port aç/kapa
- [ ] Dokümante güvenlik uyarısı + varsayılan kapalı
- [ ] Smoke: port açıkken health check

**Kapanış:** E11 verify + `verify-b11-devtools-smoke.mjs`.

---

### B12 — Mobil (ürün) — kritik delik

- [ ] Android: debug APK build CI + smoke (emülatör veya static gate)
- [ ] iOS: en az build gate (macOS runner) veya documented pipeline
- [ ] Parite checklist `DESKTOP_PARITY.md` maddelerinin %80’i “done”

**Kapanış:** `verify-b12-mobile-ship-gate.mjs`.

---

### B13 — Sync / PWA (ürün) — kritik delik

- [ ] Yer imi sync: iki profil/ cihaz simülasyonu (local-first → export/import minimum)
- [ ] PWA: install prompt + offline shell sayfası kullanıcı testi
- [ ] Hesap: opsiyonel auth stub veya SSO hazırlık ADR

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

## Hemen sonraki adım

1. **Stack merge (sıra):** [#537](https://github.com/lertivaint/lertivaint/pull/537) plan → integration → [#477](https://github.com/lertivaint/lertivaint/pull/477) → `main` → [#538](https://github.com/lertivaint/lertivaint/pull/538) ürün B1–B13.  
2. CI yeşil + `auto-merge-cursor` (stack defer; billing uyarısı → re-run).  
3. `main` push → `deploy.yml` validate + staging/production matrix.
