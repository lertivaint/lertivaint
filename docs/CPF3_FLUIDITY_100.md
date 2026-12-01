# CPF-3 OSR akıcılık — günlük sürücü %100 planı

**Hedef:** Intel CPU-OSR’da scroll/jank ve `paint_tick` Hz; arm64’te compositor ≥55–60 Hz — Chrome’a göre hissedilen **%48 → %100** (Intel resmi profil).

**Referans:** [PERFORMANCE_BUDGET.md](PERFORMANCE_BUDGET.md) · [CPF2_OSR_GPU_100.md](CPF2_OSR_GPU_100.md) · [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) CPF-3.

**Bağımlılık:** CPF-2 program-complete (`verify-cpf2-osr-100-program-complete.mjs`).

---

## Durum özeti

| Ölçek | Chrome’a göre | Kanıt |
|-------|---------------|--------|
| **Sabitler (CPF-3 bütçe)** | repo ✓ | `verify-cpf3-fluidity-budget.mjs` |
| **Hissedilen** | **~%82+** | R-0…R-10 Intel field ✓ (arm64 Hz field waiver) |
| **Hedef** | Intel Hz ≥12 smoke; arm64 ≥55 Hz | **CPF-3R-0…R-* |

---

## CPF-3R dalga tablosu

| Dalga | Odak | Verify |
|-------|------|--------|
| **R-0** | Hz + jank smoke kilidi | `verify-cpf3-fluidity-100-r0.mjs` ✓ · Intel field (Big Sur x86_64, bundled `paint_tick=ok`, 2560×1440) 
| **R-1** | Paint burst / wheel coalesce üretim | `verify-cpf3-fluidity-100-r1.mjs` ✓ (repo) |
| **R-2** | Intel scroll jank ölçüm | `verify-cpf3-fluidity-100-r2.mjs` ✓ · Intel field (scroll_jank_within_budget) |
| **R-3** | arm64 Hz / compositor present | `verify-cpf3-fluidity-100-r3.mjs` ✓ · Intel field waiver ✓ |
| **R-4** | Rakip rubriği + baseline telemetri | `verify-cpf3-fluidity-100-r4.mjs` ✓ · `mac-explorer-osr-fluidity-competitor-baseline-smoke.sh` |
| **R-5** | Intel Hz katmanı + SPA scroll golden | `verify-cpf3-fluidity-100-r5.mjs` ✓ · `mac-explorer-osr-spa-scroll-golden-smoke.sh` |
| **R-6** | arm64 Chrome 60 Hz + Intel compositor waiver | `verify-cpf3-fluidity-100-r6.mjs` ✓ · `mac-explorer-osr-arm64-chrome-60-smoke.sh` |
| **R-7** | OSR + compositor-live fused Hz + çoklu sekme stale guard | `verify-cpf3-fluidity-100-r7.mjs` ✓ · `mac-explorer-osr-fluidity-fusion-smoke.sh` |
| **R-10** | Program-complete | `verify-cpf3-fluidity-100-program-complete.mjs` ✓ · Intel field |

---

## R-4 — rakip rubriği (hissetilen ölçüm tabanı)

```bash
node scripts/verify-cpf3-fluidity-100-r4.mjs
bash scripts/mac-explorer-osr-fluidity-competitor-baseline-smoke.sh "/Applications/Lertivaint Explorer.app"
```

**Kontrat:** `cpf3-fluidity-competitor-rubric-v1` — 3 senaryo (`light_static`, `spa_scroll`, `resize_dpr`); `shell_osr_fluidity_status` / `shell_osr_fluidity_baseline_snapshot` alanları: `felt_fluidity_estimate_percent`, `matrix_profile`, `chrome_reference_hz` (60), `submit_to_present_budget_ms` (33).

Operatör artefaktı: `~/Library/Application Support/lertivaint/cpf3-fluidity-competitor-baseline.json`.

## R-5 — Intel his katmanları + SPA scroll

```bash
node scripts/verify-cpf3-fluidity-100-r5.mjs
bash scripts/mac-explorer-osr-spa-scroll-golden-smoke.sh "/Applications/Lertivaint Explorer.app"
```

**Kontrat:** `cpf3-fluidity-intel-felt-tier-v1` — kontrat **12 Hz**, his **mid 30** / **aspirational 45**; `intel_felt_tier` (`contract` | `mid` | `aspirational`). SPA: `cpf3-fluidity-spa-scroll-golden-v1` → `https://developer.mozilla.org/` 60s scroll + jank bütçesi.

**Kabuk diagnostik:** `chrome://fluidity` (omnibox veya **⌥⌘F** → **Akıcılık**). Premium gömülü yüzey: his özeti, Performans/Karşılaştır sekmeleri, koyu tema (`cpf3-fluidity-chrome-premium-v1`). Tüketici: yalnız durum + çalışma zamanı; operatör: tüm sekmeler + ham JSON (`shellSettingsShowOperatorDiag`). Eski kabuk paneli: **⋮** → **Motor ve güvenlik** (`shell-fluidity-diag-v1`); Geliştirici konsolu `⌥⌘I` (Safari Geliştir isteğe bağlı).

```bash
node scripts/verify-shell-fluidity-diag-surface.mjs
```

## R-6 — arm64 Chrome 60 Hz + Intel waiver

```bash
node scripts/verify-cpf3-fluidity-100-r6.mjs
bash scripts/mac-explorer-osr-arm64-chrome-60-smoke.sh "/Applications/Lertivaint Explorer.app"
```

**Kontrat:** `cpf3-fluidity-arm64-chrome-60-v1` — `compositor_present_hz_estimate` ≥ **60** (`arm64_chrome_hz_within_budget`); R-3 kontratı **55 Hz** taban olarak kalır. **Intel x86_64:** `intel_arm64_present_field_waiver` + `cpf3-fluidity-intel-arm64-field-waiver-v1`; saha kanıtı `testdata/osr/cpf3-fluidity-intel-field-r5-signoff-v1.json` (R-5 felt aspirational, compositor Hz yok).

## R-7 — OSR + compositor-live birleşik Hz

```bash
node scripts/verify-cpf3-fluidity-100-r7.mjs
bash scripts/mac-explorer-osr-fluidity-fusion-smoke.sh "/Applications/Lertivaint Explorer.app"
```

**Kontrat:** `cpf3-fluidity-osr-compositor-fusion-v1` — `fused_hz_estimate = max(paint_tick_hz, live_frame_hz, compositor_present_hz)`; kabuk `shell_osr_fluidity_live_frame` (compositor-live / `applyRenderPreview`). **Intel canvas (x86):** `cpf3-fluidity-intel-shm-live-present-v1` — `presentOsrLiveFrameFromCachedShm` + `requestAnimationFrame` live loop (`startCpf3OsrLiveFrameRaf`) + seyrek `osr_paint_tick` (`invokeOsrLivePresentLoop`). **Çoklu sekme:** `cpf3-fluidity-tab-sync-v1` — sekme LVOS uyuşmazlığında live rAF/paint tick sıfırlanır; `invokeOsrLivePresentLoop` aktif sekme dışı render’da çalışmaz. **Intel bellek önbelleği:** `presentOsrLiveFrameFromCachedShmFast` / `cpf3OsrShmDisplayCache` (IPC’siz ara kare). **Hz paneli:** `hz_estimate` = `fused_hz_estimate`; ayrıca `paint_tick_hz_estimate`, `live_frame_sample_count`.

### Saha ölçüm protokolü (`cpf3-fluidity-saha-measure-v1`)

1. Ship doğrula: `bash scripts/mac-explorer-quick-strings.sh` → `CPF-3 shm blit cache` OK · `strings …/explorer-desktop | grep presentOsrLiveFrameFromCachedShmFast`
2. **Hub kapalı** → `https://example.com/` → **30 sn scroll** (imleç sayfa üzerinde)
3. **⌥⌘F** → **Akıcılık** veya `chrome://fluidity` (premium özet + Performans; Baseline değil) — `cpf3-fluidity-status-last.json` güncellenir
4. Hedef (2 sn pencere): `live_frame_sample_count` ≥ **24**, `fused_hz_estimate` ≥ **12**
5. Signoff: `bash scripts/mac-explorer-cpf3-field-100-signoff.sh "/Applications/Lertivaint Explorer.app"`

Operatör: MDN scroll → **Hz → Akıcılık** — compositor-only yolda `live_frame_hz_estimate` yükselir, `intel_felt_tier` fused ile hesaplanır.

## R-0 — Hz + jank smoke

```bash
bash scripts/mac-explorer-osr-fluidity-hz-jank-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf3-fluidity-100-r0.mjs
```

**Kontrat:** `cpf3-fluidity-hz-jank-v1` — `OSR_FLUIDITY_INTEL_MIN_HZ` (12) + `paint_tick=ok` bundled + `shell_osr_fluidity_status`.

## R-1 — paint burst / wheel coalesce

```bash
node scripts/verify-cpf3-fluidity-100-r1.mjs
```

**Kontrat:** `cpf3-fluidity-paint-coalesce-v1` — `OSR_WHEEL_COALESCE_MS` (16), `OSR_REFRESH_PAINT_BURST_*` (56×16 ms), `scheduleOsrPaintAfterInput` + `startOsrRefreshPaintBurst` varsayılan; `shell_osr_fluidity_status.production_coalesce_ready`.

**Boot:** CPF-2 ile birlikte `enableOsrProductionFluidity()` — wheel coalesce ve yenileme burst’ü `cpf3-fluidity-boot-paint-defer-v1` ile boot / ilk commit sonrası; cold nav sırasında yalnızca `navPending` pump ve `kickOsrPaintBurst({ force: true })`.

## R-2 — Intel scroll jank

```bash
node scripts/verify-cpf3-fluidity-100-r2.mjs
bash scripts/mac-explorer-osr-scroll-jank-smoke.sh
```

**Kontrat:** `cpf3-fluidity-scroll-jank-v1` — wheel `paint_tick` > **33 ms** → `shell_osr_scroll_jank_sample`; 60 s pencerede `scroll_jank_count_60s` ≤ **24** (`scroll_jank_within_budget`).

## R-3 — arm64 compositor present

```bash
node scripts/verify-cpf3-fluidity-100-r3.mjs
bash scripts/mac-explorer-osr-arm64-fluidity-present-smoke.sh
```

**Kontrat:** `cpf3-fluidity-arm64-present-v1` — `shell_osr_compositor_present_tick` başarılı çağrılar → 2 s pencerede `compositor_present_hz_estimate` ≥ **55** (`arm64_present_hz_within_budget`); `shell_osr_fluidity_status`. Intel x86_64: repo verify + CPF-2R-5 compositor gate waiver (field Hz yok).

## R-10 — program-complete

```bash
node scripts/verify-cpf3-fluidity-100-program-complete.mjs
bash scripts/mac-explorer-osr-fluidity-program-complete-smoke.sh
bash scripts/mac-explorer-cpf3-field-100-signoff.sh
node scripts/verify-cpf3-field-100-signoff.mjs
```

**Kontrat:** `cpf3-fluidity-program-complete-v1` — R-0…R-7 (`verify-cpf3-fluidity-100-r7.mjs` zinciri) + `fluidity_competitor_gate` + B5 + `cpf3-fluidity-chrome-premium-v1` (`verify-shell-fluidity-diag-surface.mjs`). Çoklu sekme köprüsü: `cpf3-fluidity-tab-sync-v1` + CPF-2 `cpf2-osr-multi-tab-lvos-v1`.

Bootstrap: `data-cpf3-fluidity-program-complete-contract`, `data-cpf3-fluidity-chrome-premium-contract`, `data-cpf3-fluidity-program-ready`, `data-cpf3-fluidity-tab-sync-contract`, `data-cpf3-fluidity-tab-sync-ready`, `data-cpf3-fluidity-intel-hz-percent`, `data-cpf3-fluidity-scroll-jank-percent`, `data-cpf3-fluidity-arm64-present-percent`, `data-cpf3-fluidity-felt-target-percent` (hedef **98** his).