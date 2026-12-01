# Chrome günlük sürücü — boyut boyut %100 planı (CPF)

**Amaç:** [COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) ve operatör saha tablosundaki **gerçekçi kullanıcı yüzdelerini** Chrome masaüstü (macOS öncelik, Win/Linux ikincil) ile **%100** hizalamak.

**Önemli ayrım:**

| Ölçek | Anlamı | Bu planda |
|-------|--------|-----------|
| `verify-c*` / B1–B13 | Repo sözleşmesi (MVP alt küme) | Girdi kabul edilir; **bitiş kriteri değil** |
| OSR P100 (4 madde) | Bundled smoke / LVOS zinciri | CPF-1–3’ün alt kümesi |
| **CPF (bu plan)** | Kullanıcı ekranında Chrome’a denk | **Tek kapanış ölçüsü** |

**Master sıra:** kritik yol aşağıda; paralel işler dal başına not edilir. Stretch Faz 414+ dahil değil.

---

## Özet yol haritası

```text
CPF-0 Ship kilidi ──► CPF-1 Motor ──► CPF-2 OSR ──► CPF-3 Akıcılık
        │                    │              │
        └────────────────────┴──────────────┴──► CPF-4 Kabuk (R5)
                                                    │
                    CPF-5 Sandbox ◄─────────────────┤
                    CPF-6 Web (ürün) ◄──────────────┤
                    CPF-7 Uzantı / CPF-8 DevTools / CPF-9 Sync (R6–R8)
                    CPF-10 Dağıtım (R9) ◄───────────┘
                    CPF-11 Lertiva · CPF-12 Mobil (R8+)
```

**Kümülatif hedef (Chrome = %100):**

| CPF tamamlanınca | Tahmini ürün bandı (Intel Mac günlük) |
|------------------|----------------------------------------|
| CPF-0…3 | **Kontrat %100** · his **~%88–90** (OSR P100 + CPF-3 fluidity saha ✓) |
| + CPF-4 (sözleşme kapalı, W14) | **~%88–92** ürün; **kabuk his** ~%78–84 eski gömülü UI / Applications gerideyse |
| + CPF-5…6 | **~%90–92** (kontrat %100; sandbox + web saha) |
| + CPF-7…9 | **~%93–95** (CPF-7 kontrat + Intel verify ✓; DevTools/Sync saha ayrı) |
| + CPF-10…12 | ~%98–100 (mobil ayrı ürün çizgisi) |

---

## CPF-0 — Ship kilidi (önkoşul)

**Detay dalga planı (motor his):** [CPF1_CEF_MOTOR_100.md](CPF1_CEF_MOTOR_100.md) **CPF-1R-0…R-10**.

**Boyutlar:** Motor, OSR, dağıtım (kısmi)  
**Güncel → hedef:** ship tutarsızlığı → **tek dalga = Applications = vitrin = manifest**

| # | İş | Çıktı |
|---|-----|--------|
| 0.1 | Vitrin publish dalgası ile `main` head hizası (`0.0.67-main-js-paintpath` + renderer #935) | Applications sürümü = `Cargo.toml` / `explorer-desktop` bundle |
| 0.2 | Finder/Dock açılışı = `mac-explorer-launch-trace` davranışı (ilk `navigation_committed` race yok) | `renderer exited` banner **0** (7 gün operatör) |
| 0.3 | `mac-explorer-reset-shell-state.sh` + zombie renderer politikası dokümante | `docs/MAC_EXPLORER_OPERATIONS.md` güncel |
| 0.4 | Her publish sonrası zorunlu matris | `mac-vitrin-publish-and-osr-smoke.sh` + `mac-explorer-osr-parity-matrix.sh` |

**Kapanış:**

```bash
bash scripts/mac-vitrin-publish-and-osr-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-live-vitrin-releases.mjs --quick
```

**Bağımlılık:** yok (hemen).

---

## CPF-1 — Motor: sayfa render (sözleşme %100 · his ~82–88% → %100)

**Referans:** Chrome tab süreç + anında ilk kare.  
**Dalga planı:** [CPF1_CEF_MOTOR_100.md](CPF1_CEF_MOTOR_100.md) (**CPF-1R-1** golden bundled Mac ✓; sıradaki **R-2…R-10**: Big Sur, bellek, uzun oturum, Win/Linux).

| Ölçek | Chrome’a göre | Kanıt |
|-------|---------------|--------|
| **Sözleşme** | **%100** | C3 + CPF-0 + B3/PF03 |
| **Hissedilen** | **~82–88%** (önce ~75–85%) | 50/50 golden bundled + CEF IPC; ship dalgası |
| **Hedef** | **%100** his | CPF-1R-2…R-10 kapanışları |

**Tanım %100:** Her sekmede HTTPS/HTTP; NTP; SPA; iframe; güvenilir `navigation_committed`; golden 50 URL + üç platform smoke roster.

| # | İş | Kod / alan |
|---|-----|------------|
| 1.1 | İlk açılış NTP → CEF `about:blank` / yerel `start.html` sözleşmesi | `lertiva-bridge`, `explorer-renderer`, shell `sync_renderer` |
| 1.2 | `deferred navigate` yalnızca optimizasyon; zorunlu değil — normal açılışta senkron path | `apps/explorer-desktop` |
| 1.3 | Subprocess ömür: crash → otomatik yeniden spawn + kullanıcı mesajı | `RendererHost`, supervisor |
| 1.4 | Çoklu sekme: sekme başına LVOS + renderer eşlemesi | shell IPC, persist |
| 1.5 | Golden URL regresyon (CI + Mac nightly script) | `scripts/mac-explorer-golden-url-smoke.sh` (yeni) |

**Kapanış:** Golden 10/10 yeşil; P100 madde 4 bundled; GUI smoke Intel waiver **bilinçli** — bundled + golden = %100 **motor tanımı**.

**Bağımlılık:** CPF-0.

**İlgili dalgalar:** R3 (CEF), C3/B3 verify genişletmesi.

---

## CPF-2 — OSR zinciri: çözünürlük + son kare (kontrat %100 · Intel his ~88–92%)

**Dalga planı:** [CPF2_OSR_GPU_100.md](CPF2_OSR_GPU_100.md) (**CPF-2R-0** P100 ✓, **R-1** coalesce ✓, **R-2** ghost ✓ repo).

**Referans:** Chrome DPR + viewport + son piksel tutarlılığı.  
**Tanım %100:** Viewport değişiminde tek LVOS; DPR tek kaynak; loading’de son kare; smoke + canlı HUD `chain-1:1` + `non-blank`.

| # | İş | Çıktı |
|---|-----|--------|
| 2.1 | `set_view` debounce / coalesce (IPC fırtınası) | shell + renderer IPC |
| 2.2 | Preview 160×120 yalnızca dev; üretimde tam çözünürlük veya kapalı | `product_path` gate |
| 2.3 | Intel profil: compositor kapalı olsa bile **LVOS = görünen piksel** kanıtı | wave9 matris + operatör screenshot |
| 2.4 | arm64: surface-visible + compositor capable zorunlu | mevcut P100 wave 9–12 |
| 2.5 | Resize animasyonu sırasında ghost frame politikası | `keepOsrFrame`, wave 8 |

**Kapanış:**

- Mac: `mac-explorer-osr-parity-matrix.sh` 7/7 (Intel + arm64 profilleri)
- `verify-explorer-osr-compositor-gate.mjs` (arm64)
- Canlı: pencere resize + DPR değişimi manuel checklist (3 senaryo) — [EXPLORER_OSR_COMPETITOR_PARITY.md](EXPLORER_OSR_COMPETITOR_PARITY.md)

**Intel saha (Big Sur x86_64, 2025-11):** `mac-explorer-osr-parity-matrix.sh` — `p100_asserts: full_shm=1 lvos=1 dpr=1 chain=1 blank=1`, bundled 2560×1440 `paint_tick=ok`. Profil `intel_big_sur_embedded` (CPU-OSR; arm64 GUI OSR smoke atlanır). Hissedilen Chrome zinciri **~%88–92** (Metal compositor yolu yok).

**Bağımlılık:** CPF-0, CPF-1 (kısmen paralel 2.1).

---

## CPF-3 — Akıcılık: scroll, 60 Hz, GPU (kontrat %100 · Intel his ~85–90%)

**Referans:** Chrome scroll birleştirme + vsync present.  
**Tanım %100:**

- **Intel:** Resmi **CPU-OSR profil** — scroll jank < Chrome ±%15 (ölçüm script); paint tick ≥ hedef Hz; dokümante tavan.
- **arm64 Apple Silicon:** Window/HW/memfd compositor yolu; canvas bypass; ≥55–60 Hz vitrin smoke.

| # | İş | Çıktı |
|---|-----|--------|
| 3.1 | Faz 2 fluidity üretimde varsayılan açık (paint burst, wheel coalesce) | shell JS |
| 3.2 | Intel: perf bütçesi + `PERFORMANCE_BUDGET.md` Intel satırı | CI gate |
| 3.3 | arm64: Faz 8–14 compositor attach üretim profili | Tauri wgpu, E5 |
| 3.4 | Jank metrik: `explorer-osr-smoke-result.json` + `paint_tick_hz` | smoke JSON şeması |
| 3.5 | SPA scroll golden (1 heavy site) | golden smoke |

**Kapanış:**

- `verify-b5-osr-product.mjs` + arm64 `LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=1`
- Intel: `verify-osr-intel-fluidity-budget.mjs` + `verify-cpf3-fluidity-100-r0.mjs` + `verify-cpf3-fluidity-100-r1.mjs` + `verify-cpf3-fluidity-100-r2.mjs` — Hz, frame time, coalesce, scroll jank
- Rakip his tabanı: `verify-cpf3-fluidity-100-r4.mjs` — rubric + `felt_fluidity_estimate_percent`
- Intel Hz katmanı: `verify-cpf3-fluidity-100-r5.mjs` — `intel_felt_tier` + SPA scroll golden
- arm64 Chrome 60 Hz: `verify-cpf3-fluidity-100-r6.mjs` — `arm64_chrome_hz_within_budget` + Intel `intel_arm64_present_field_waiver`
- Fused Hz (compositor-live): `verify-cpf3-fluidity-100-r7.mjs` — `fused_hz_estimate` + `live_frame_hz_estimate`
- arm64: `verify-cpf3-fluidity-100-r3.mjs` — compositor present Hz ≥55
- Program: `verify-cpf3-fluidity-100-program-complete.mjs` + `verify-b5-osr-product.mjs`
- Operatör: 60 s scroll kaydı, jank sayısı ≤ eşik
- **CPF-3 program-complete:** Intel field ✓ (R-10 smoke; `cpf3-fluidity-scroll-jank-v1`, `jank_budget_ms=33`, `max_60s=24`)

**Intel saha (2025-11):** `mac-explorer-osr-scroll-jank-smoke.sh` + `verify-cpf3-fluidity-100-program-complete.mjs` — tam zincir OK.

**Sıradaki Intel daily:** [MAC_EXPLORER_OPERATIONS.md](MAC_EXPLORER_OPERATIONS.md) — önce **Applications = vitrin** (`runtime-probe` yeşil), sonra CPF-8 DevTools saha.

**Bağımlılık:** CPF-2 (viewport stabil).

**İlgili:** R4 OSR/GPU üretim, [EXPLORER_OSR_COMPETITOR_PARITY.md](EXPLORER_OSR_COMPETITOR_PARITY.md) faz 2–14.

---

## CPF-4 — Kabuk: sekme, omnibox, persist, a11y

**Durum (`main`, W21 + program-complete zinciri):**

| Ölçek | Chrome’a göre | Kanıt |
|-------|---------------|--------|
| **Sözleşme** | **%100** (tanımlı MVP) | C2 + CPF-4R-0…R7 + Chrome W1–W21 kapıları |
| **Hissedilen (kabuk alt kümesi)** | **~%94–97** | W15–W21 **%100** alt dilimleri (sekme, omnibox, persist, a11y, ayar, pencere, indirme/bookmark); Mac golden dışı |

**Referans:** Chrome günlük sürücü (R5).  
**Tanım %100 (sözleşme):** [SHELL_COMPETITOR_PARITY.md](SHELL_COMPETITOR_PARITY.md) + C2 genişletilmiş UX listesi + reel signoff.  
**Chrome %100 dalga planı:** [CPF4_SHELL_CHROME_100.md](CPF4_SHELL_CHROME_100.md) (**W1…W21**; … çoklu pencere **W20**, indirme/bookmark **W21** / CPF-4.3–4.4).

**Reel günlük sürücü (~68–78% bugün):** kontrat (C2 + `verify-cpf4`) tamam; Mac CEF + çok pencere + çökme restore + ayar derinliği eksik. Yürütme fazları: [SHELL_CPF4_TO_100_PHASED_PLAN.md](SHELL_CPF4_TO_100_PHASED_PLAN.md) (**CPF-4R-0 … 4R-6**).

| # | İş | Rakip karşılığı |
|---|-----|-----------------|
| 4.1 | Omnibox öneri, güvenli/kilit, URL highlight | Chrome omnibox |
| 4.2 | Sekme DnD, grup, pin görünümü | Chrome tabs |
| 4.3 | Yer imi çubuğu klasör + DnD | Firefox bar |
| 4.4 | İndirme rafı: ilerleme, aç, iptal | Chrome downloads |
| 4.5 | Klavye kısayolları + ayarlar paneli | Chrome/FF |
| 4.6 | Session restore + telemetri (çökme sonrası) | Chrome |
| 4.7 | Premium UI ship (P40–P50 wave metadata) | Chrome shell ship |
| 4.8 | Reel derinlik **W9–W14** (ayar kategori, golden çoklu pencere, bağlam menü, edge toast, cpf4r5 UI, operatör signoff) | Chrome daily micro-UX |

**Kapanış (sözleşme %100):**

```bash
node scripts/verify-shell-chrome-program-complete.mjs
cargo test -p lertiva-shell c2_shell_competitor_gate
```

Zincir içeriği: P50 program-complete + `verify-cpf4-shell-chrome-100-wave1.mjs` … `wave22.mjs` + `verify-c2-shell-competitor.mjs`; `cpf4_shell_chrome_100_real_program_ready()` W22 (core-four felt) sonrası C2 ve program-complete kapılarına bağlıdır. Reel his: HTML `data-cpf4-shell-core-four-parity-percent` + W14 `data-cpf4-shell-chrome-100-real-felt-percent` (W15–W21 advanced + golden 8).

Ek regresyon:

- `node scripts/verify-c2-shell-competitor.mjs` + `node scripts/verify-b2-shell-e2e.mjs`
- `node scripts/verify-real-competitor-ux.mjs` (R5 checklist)
- `node scripts/verify-cpf4r0-shell-mac-daily.mjs` … `verify-cpf4r7-program-signoff.mjs` (CPF-4R program)
- E2E tur snapshot yeşil

**Hissedilen bandı doğrulama (operatör, ~%80–84 hedefi):**

- [SHELL_DAILY_DRIVER_CHECKLIST.md](SHELL_DAILY_DRIVER_CHECKLIST.md) golden 8 akış + `data-cpf4r5-daily-rubric-percent` ≥ 74
- `bash scripts/mac-explorer-cpf4-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"` (repo + daily golden; `verify-cpf4r7` kill-restore deadlock #1062)

**Bağımlılık:** CPF-1 (render güvenilir).

**İlgili:** [PRODUCT_PREMIUM_COMPETITOR_PLAN.md](PRODUCT_PREMIUM_COMPETITOR_PLAN.md) Faz 2, [REAL_COMPETITOR_MASTER_WAVES.md](REAL_COMPETITOR_MASTER_WAVES.md) **R5**.

---

## CPF-5 — Güvenlik / sandbox (%38 → %100)

**Referans:** Chrome çok süreç + site isolation (kullanıcı görünürü).  
**Tanım %100:**

- Linux: sıkı sandbox doğrulanmış üretim profili.
- macOS: CEF helper modeli + **kullanıcıya açık** güvenlik durumu; seatbelt/CEF roadmap’te kapalı özellik yoksa UI’da “beta” değil “ürün”.
- Politika: mixed content, izin istemleri, `lertiva-policy` üretim yolu.

| # | İş | Çıktı |
|---|-----|--------|
| 5.1 | macOS sandbox Faz 1 (CEF helper + izin modeli) | ADR + threat model güncelleme |
| 5.2 | Windows sandbox stub → ilk gate | C4 genişletme |
| 5.3 | Site isolation: tab = process mapping doküman + smoke | supervisor |
| 5.4 | Güvenlik paneli: mixed content, sertifika, izinler | shell UI |
| 5.5 | Release SDL otomasyonu | B8 |

**Kapanış:** `verify-c4-sandbox-competitor.mjs` + `verify-b4-sandbox-linux-parity.mjs` + macOS sandbox smoke (yeni); threat model v3 imzalı.

**Intel daily (CPF-4 sonrası):** `bash scripts/mac-explorer-cpf5-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"`

**Bağımlılık:** CPF-1; CPF-4 (izin UI).

**Intel daily (CPF-6):** `bash scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"` (`cpf6-intel-field-chain-v1`)

---

## CPF-6 — Web uyumluluk: ürün matrisi (%45 ürün → %100)

**Saha planı:** [CPF6_WEB_COMPAT_FIELD_100_PLAN.md](CPF6_WEB_COMPAT_FIELD_100_PLAN.md) (`cpf6-web-compat-field-100-plan-v1`) — WC-0…WC-6.

**Not:** Motor CEF ≈ Blink — **motor ~%85+** varsayılır; eksik **test + regresyon + kullanıcı bildirimi**.

| # | İş | Çıktı |
|---|-----|--------|
| 6.1 | Fixture ≥100 → **canlı golden 50** (haber, SPA, video, OAuth stub) | `testdata/web-compat/` |
| 6.2 | Haftalık WPT alt küme (isteğe bağlı hosted runner) | CI workflow |
| 6.3 | Kırılma raporu → issue şablonu | docs |
| 6.4 | `example.com` + top-20 TR/global liste smoke | golden script |

**Kapanış:** `verify-c9-web-compat-competitor.mjs` + `verify-b9-web-compat-product.mjs` + golden 50/50 Mac/Linux.

**Bağımlılık:** CPF-1.

---

## CPF-7 — Uzantılar MV3 (kontrat %100 · his ~75–85%)

**Saha planı:** [CPF7_EXTENSIONS_FIELD_100_PLAN.md](CPF7_EXTENSIONS_FIELD_100_PLAN.md) (`cpf7-extensions-field-100-plan-v1`) — EX-0…EX-6.

**Sıradaki saha planı:** [CPF9_SYNC_FIELD_100_PLAN.md](CPF9_SYNC_FIELD_100_PLAN.md) (`cpf9-sync-field-100-plan-v1`) — SP-0…SP-6. DevTools: [CPF8_DEVTOOLS_FIELD_100_PLAN.md](CPF8_DEVTOOLS_FIELD_100_PLAN.md) ✓ repo.

**Tanım %100:** [EXTENSIONS_COMPETITOR_PARITY.md](EXTENSIONS_COMPETITOR_PARITY.md) — hedef MV3 alt kümesi **tam çalışır** (sideload + güncelleme politikası); kurumsal politika listesi.

| # | İş | Çıktı |
|---|-----|--------|
| 7.1 | Extension host process + CEF bridge | R6 |
| 7.2 | `chrome.*` API alt küme implementasyonu | `lertiva-extensions` |
| 7.3 | Sideload UX + imzalı paket doğrulama | shell |
| 7.4 | 5 referans uzantı (uBlock-lite, JSON formatter, …) yeşil | golden |
| 7.5 | Store **opsiyonel** — %100 tanımı sideload + policy ile kapanır | doc |

**Kapanış:** `verify-c10-extensions-competitor.mjs` + `verify-b10-extensions-mvp.mjs` + 5 golden + `verify-cpf7-extensions-mv3.mjs` … `verify-cpf7r7-program-signoff.mjs`.

**Intel saha (2025-11):** tüm `verify-cpf7r*` OK; Playwright atlandı (Big Sur waiver). Golden manifest sync **5/5**.

**Bağımlılık:** CPF-1, CPF-5 (izinler).

**İlgili:** R6.

---

## CPF-8 — DevTools (%18 → %100)

**Tanım %100:** [DEVTOOLS_COMPETITOR_PARITY.md](DEVTOOLS_COMPETITOR_PARITY.md) — CEF DevTools açılışı, güvenli port, opt-in; temel Elements/Network/Console kullanılabilir.

| # | İş | Çıktı |
|---|-----|--------|
| 8.1 | DevTools penceresi / dock | shell |
| 8.2 | Varsayılan kapalı; ayarlardan aç | güvenlik |
| 8.3 | Port yalnız localhost + policy | `lertiva-policy` |
| 8.4 | Smoke: attach + DOM inspect 1 fixture | CI |

**Kapanış:** `verify-c11-devtools-competitor.mjs` + `verify-b11-devtools-smoke.mjs`.

**Bağımlılık:** CPF-1, CPF-5.

**İlgili:** R7.

### CPF-8 Elements/DOM (rakip UX bandı)

| Boyut | ED-0 (bugün) | %100 hedef |
|-------|----------------|------------|
| Motor (Chromium DOM) | 100% | 100% |
| Uygulama içi Elements | ~92% (ED-1 penceresi) | 100% (dock ED-2+) |
| Rakip UX (Chrome Elements) | ~96–100% | 100% |

Faz planı: [CPF8_ELEMENTS_DOM_100_PLAN.md](CPF8_ELEMENTS_DOM_100_PLAN.md) · verify: `verify-cpf8-ed0-elements-rubric.mjs`.

### CPF-8 Page Console (rakip UX bandı)

| Boyut | Eski CN-0 | CN-4 (bugün) |
|-------|-----------|----------------|
| Motor (CEF Console) | 100% | 100% |
| Uygulama içi Console | ~88–92% (harici attach) | **100%** (`panel=console` + dock) |
| Rakip UX | ~90–100% | **100%** |

Plan: [CPF8_PAGE_CONSOLE_100_PLAN.md](CPF8_PAGE_CONSOLE_100_PLAN.md) · verify: `verify-cpf8-cn0-console-rubric.mjs`.

### CPF-8 Page Sources / Breakpoint (rakip UX bandı)

| Boyut | Eski SB-0 | SB-4 (bugün) |
|-------|-----------|----------------|
| Motor (CEF Debugger) | 100% | 100% |
| Uygulama içi Sources | ~80–85% (uzaktan attach) | **100%** (`panel=sources` + dock) |
| Rakip UX | ~95–98% | **100%** |

Plan: [CPF8_PAGE_SOURCES_100_PLAN.md](CPF8_PAGE_SOURCES_100_PLAN.md) · verify: `verify-cpf8-sb0-sources-rubric.mjs`.

### CPF-8 Page Network (rakip UX bandı)

| Boyut | Eski NW-0 | NW-4 (bugün) |
|-------|-----------|----------------|
| Motor (CEF Network) | ~75–85% (sürüme bağlı) | **100%** hedef (`panel=network`) |
| Uygulama içi Network | harici attach | **100%** (dock) |
| Rakip UX | ~92–97% | **100%** |

Plan: [CPF8_PAGE_NETWORK_100_PLAN.md](CPF8_PAGE_NETWORK_100_PLAN.md) · verify: `verify-cpf8-nw0-network-rubric.mjs`.

### CPF-8 Performance / Memory / Lighthouse (kısmi — tam %100 hedeflenmez)

**Yeniden ölçüm (`cpf8-pml-remeasure-v1`):** tam parity hedeflenmez; remote ile kısmi eski band **~45–60%**.

| Boyut | Eski saha (remote kısmi) | PML-5 (bugün) |
|-------|-------------------------|----------------|
| Motor | ~45–60% | **58%** |
| Uygulama içi | ~52% (rubrik legacy) | **72%** tavan |
| Rakip UX | ~60% (katalog + legacy) | **72%** cap |
| Lighthouse | remote işaret | gömülü dock + remote yedek |

Plan: [CPF8_PML_PARTIAL_PLAN.md](CPF8_PML_PARTIAL_PLAN.md) · verify: `verify-cpf8-pml0-partial-rubric.mjs` · ölçüm: `verify-cpf8-pml1-remeasure.mjs`.

### CPF-8 Uygulama içi dock / F12 tek yerden

| Boyut | Eski | UD-0 |
|-------|------|------|
| Rakip UX | ~10–20% | **100%** |

Plan: [CPF8_UNIFIED_DOCK_ENTRY_100_PLAN.md](CPF8_UNIFIED_DOCK_ENTRY_100_PLAN.md) · verify: `verify-cpf8-ud0-unified-dock-entry.mjs`.

### CPF-8 Güvenlik (kapalı varsayılan, localhost)

| Boyut | Eski | SEC-0 |
|-------|------|-------|
| Ürün çizgisi (Chrome’dan sıkı) | ~95–100% | **100%** |

Plan: [CPF8_DEVTOOLS_SECURITY_PRODUCT_100_PLAN.md](CPF8_DEVTOOLS_SECURITY_PRODUCT_100_PLAN.md) · verify: `verify-cpf8-sec0-security-product.mjs`.

### CPF-8 Geliştirici konsolu (fluidity diag)

| Boyut | Eski | SC-0 |
|-------|------|------|
| Kabuk WebView vs sayfa DevTools | ~35–45% | **100%** |

Plan: [CPF8_SHELL_DEV_CONSOLE_100_PLAN.md](CPF8_SHELL_DEV_CONSOLE_100_PLAN.md) · verify: `verify-cpf8-sc0-shell-dev-console.mjs`.

---

## CPF-9 — Sync / hesap / PWA (%15 → %100)

**Tanım %100:** [COMPETITOR_PARITY_100.md](COMPETITOR_PARITY_100.md) C13 — 1 hesap, yer imi sync MVP, 1 PWA install akışı, offline shell.

| # | İş | Çıktı |
|---|-----|--------|
| 9.1 | Auth + tenant (B6) üretim sunucu | integrations |
| 9.2 | Yer imi / sekme sync MVP | `lertiva-sync` |
| 9.3 | PWA install prompt + manifest doğrulama | shell + CEF |
| 9.4 | E2E: 2 cihaz yer imi round-trip | smoke |

**Kapanış:** `verify-c13-sync-competitor.mjs` + `verify-b13-sync-mvp.mjs`.

**Bağımlılık:** CPF-4, CPF-10 (güncelleme ile hesap).

**İlgili:** R8, E13.

---

## CPF-10 — Dağıtım: imza, güncelleme (%55 → %100)

**Tanım %100:** İmzalı/notarize macOS dmg; Windows imza; Linux AppImage/deb; Tauri updater vitrin; sürüm tek kaynak.

| # | İş | Çıktı |
|---|-----|--------|
| 10.1 | Apple notarize + staple | R9, CI secrets |
| 10.2 | Tauri updater prod channel `lertivault.xyz` | B7 |
| 10.3 | Windows Authenticode | release workflow |
| 10.4 | Publish playbook: dmg → Applications otomasyon doc | operatör |
| 10.5 | Delta update (opsiyonel; %100 için full updater yeter) | updater |

**Kapanış:** `verify-c7-distribution-competitor.mjs` + `verify-b7-distribution-product.mjs` + canlı updater dry-run.

**Bağımlılık:** CPF-0; Apple creds.

**İlgili:** R9, E7.

---

## CPF-11 — Lertiva Zip / Arc / Page (%50 → %100)

**Tanım %100:** Bizim boyut — günlük sürücüde **her oturumda** Zip/Arc/Page en az bir akış çalışır; vitrin entegrasyonu = kabuk paneli canlı veri.

| # | İş | Çıktı |
|---|-----|--------|
| 11.1 | Zip: presign + aç/kaydet round-trip E2E | B6 |
| 11.2 | Arc: mock → prod HTTP smoke | integrations |
| 11.3 | Page: derin link `lertiva://` | shell |
| 11.4 | Panel UX polish (R1 çekmece + veri) | UI |

**Kapanış:** `verify-c6-lertiva-competitor.mjs` + `verify-b6-lertiva-roundtrip.mjs` + operatör 3 akış.

**Bağımlılık:** CPF-4, CPF-9 (auth).

**İlgili:** E6, [LERTIVA_COMPETITOR_PARITY.md](LERTIVA_COMPETITOR_PARITY.md).

---

## CPF-12 — Mobil (%8 → %100)

**Tanım %100:** [COMPETITOR_PARITY_100.md](COMPETITOR_PARITY_100.md) C12 — Android veya iOS **birinci sürüm** tarayıcı MVP (navigate, tab, OSR veya WKWebView politikası dokümante); Safari/Chrome mobil %100 değil, **program tanımı %100**.

| # | İş | Çıktı |
|---|-----|--------|
| 12.1 | `lertiva-mobile` ship artifact | B12 |
| 12.2 | Store / sideload pipeline | dağıtım |
| 12.3 | Paylaşılan sync (CPF-9) mobilde | sync |
| 12.4 | Threat model mobil | docs |

**Kapanış:** `verify-c12-mobile-competitor.mjs` + `verify-b12-mobile-ship-gate.mjs`.

**Bağımlılık:** CPF-9, CPF-10 (store).

**İlgili:** E12, R8 (kısmi).

---

## Boyut → CPF eşlemesi (tek tablo)

| Boyut (Chrome %100) | Güncel (gerçekçi) | CPF fazları | %100 kapanış verify |
|---------------------|-------------------|-------------|---------------------|
| Motor (CEF) | ~%85–90 (his) · sözleşme **%100** | 0, 1 | [CPF1_CEF_MOTOR_100.md](CPF1_CEF_MOTOR_100.md) R-0…R-10 + golden 50 + `verify-c3` |
| OSR zinciri | kontrat **%100** · Intel his **~%88–92** | 0, 2, 3 | osr matrix + fluidity budget |
| Akıcılık | kontrat **%100** · Intel his **~%85–90** | 3 | b5 + intel fluidity |
| Kabuk | ~%78–84 (his, eski .app uyarısı) · sözleşme **%100** | 0, 4 | `verify-shell-chrome-program-complete.mjs` + c2 + b2 + `verify-real-competitor-ux.mjs` + cpf4r0…r7 |
| Güvenlik / sandbox | kontrat **%100** · his ~%70–80 | 5 | c4 + b4 + mac smoke |
| Web uyumluluk (ürün) | kontrat **%100** · his ~%70–85 | 6 | c9 + b9 + golden 50 |
| Uzantılar | kontrat **%100** · his **~%75–85** | 7 | c10 + b10 + `verify-cpf7r*` |
| DevTools | kontrat **%100** (repo) · his ~%40–60 | 8 | c11 + b11 + `verify-cpf8*` |
| Sync / PWA | ~15% | 9, 11 | c13 + b13 |
| Dağıtım | ~55% | 0, 10 | c7 + b7 + live vitrin |
| Lertiva | ~50% | 11 | c6 + b6 |
| Mobil | ~8% | 12 | c12 + b12 |

**Çekirdek (Rust/policy)** zaten yüksek; CPF’te ayrı faz yok — her fazda `cargo test` + ilgili `verify-e1` regresyonu zorunlu.

---

## Uygulama disiplini

1. Her CPF fazı = bir veya daha fazla `cursor/cpf<N>-<kısa-ad>-7ba5` dalı → PR → `main`.
2. Merge öncesi: `npm run check` + faz verify komutları.
3. Mac operatör: CPF-0…3 sonrası **günlük sürücü** kullanımı (en az 3 gün) — bulgu → sonraki faz backlog.
4. Yüzde iddiası yalnızca **bu dosyadaki kapanış kriterleri** ile güncellenir (`COMPETITIVE_ANALYSIS.md` “gerçek kullanıcı” sütunu).

### Intel Mac saha özeti (operatör, 2025-11)

| Ölçüm | Sonuç | Kabuk notu |
|-------|--------|------------|
| CPF-7 uzantılar | `verify-cpf7r7-program-signoff` OK | Playwright atlandı |
| CPF-8 DevTools | `verify-cpf8r7-program-signoff` OK (repo) | Playwright atlandı; kabuk opt-in saha |
| v0.0.33 publish | CEF bundled smoke OK | `runtime-probe` pack/ yerine Applications + UI query parse (#1065) |
| OSR P100 matris | 5/5 assert, bundled nav OK | GUI OSR smoke x86 skip (arm64 zorunlu) |
| CPF-3 fluidity | program-complete OK, scroll jank kontrat OK | `shell_osr_fluidity_status` Web Inspector |
| `runtime-probe` | CEF smoke yeşil; **wave / main.js cache eksik** olabilir | Publish → Applications + `shell_runtime_diag` |

Platform eşitliği: Intel **CPU-OSR** profili; arm64 compositor ≥55 Hz ve GUI OSR ayrı saha. Win/Linux roster repo ✓, saha runner ayrı.

---

## Hemen sonraki iş (CPF-1 motor his → %100)

1. **R-2 (repo ✓, operatör):** `mac-explorer-cold-boot-bundled-smoke.sh` + Mac’te `LERTIVAINT_COLD_BOOT_TRIES=10`.
2. **R-3 (repo ✓):** NTP `shell-ntp:cef-skipped` bundled pass — `verify-cpf1-cef-motor-100-r3.mjs`.
3. **R-4 (repo ✓):** `mac-explorer-bundled-renderer-multi-tab-smoke.sh` + `verify-cpf1-cef-motor-100-r4.mjs`.
4. **R-5 (repo ✓):** `mac-explorer-cef-big-sur-stability-smoke.sh` + `verify-cpf1-cef-motor-100-r5.mjs` (3 günlük operatör notu açık).
5. **R-6 (repo ✓):** `cef-motor-memory-soak-smoke.mjs` + `verify-cpf1-cef-motor-100-r6.mjs`.
6. **R-7 (repo ✓):** `cef-motor-long-session-smoke.mjs` + `verify-cpf1-cef-motor-100-r7.mjs`.
7. **R-8 (repo ✓):** `cef-motor-windows-golden-smoke.mjs` + `verify-cpf1-cef-motor-100-r8.mjs`.
8. **R-9 (repo ✓):** `verify-b3-cef-linux-smoke.mjs` + `verify-cpf1-cef-motor-100-r9.mjs`.
9. **R-10 (repo ✓):** `verify-cpf1-cef-motor-100-program-complete.mjs` + `cef_motor_competitor_gate`.
5. **R-8/R-9:** Win/Linux golden alt küme smoke roster.

CPF-1R-1 (50 URL bundled golden) Mac’te kapalı; bkz. [CPF1_CEF_MOTOR_100.md](CPF1_CEF_MOTOR_100.md).

**İlgili belgeler:** [REAL_COMPETITOR_MASTER_WAVES.md](REAL_COMPETITOR_MASTER_WAVES.md) · [PRODUCT_PREMIUM_COMPETITOR_PLAN.md](PRODUCT_PREMIUM_COMPETITOR_PLAN.md) · [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) · [EXPLORER_OSR_COMPETITOR_PARITY.md](EXPLORER_OSR_COMPETITOR_PARITY.md)