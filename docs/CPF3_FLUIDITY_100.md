# CPF-3 OSR akıcılık — günlük sürücü %100 planı

**Hedef:** Intel CPU-OSR’da scroll/jank ve `paint_tick` Hz; arm64’te compositor ≥55–60 Hz — Chrome’a göre hissedilen **%48 → %100** (Intel resmi profil).

**Referans:** [PERFORMANCE_BUDGET.md](PERFORMANCE_BUDGET.md) · [CPF2_OSR_GPU_100.md](CPF2_OSR_GPU_100.md) · [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) CPF-3.

**Bağımlılık:** CPF-2 program-complete (`verify-cpf2-osr-100-program-complete.mjs`).

---

## Durum özeti

| Ölçek | Chrome’a göre | Kanıt |
|-------|---------------|--------|
| **Sabitler (CPF-3 bütçe)** | repo ✓ | `verify-cpf3-fluidity-budget.mjs` |
| **Hissedilen** | **~%72–78** | R-0 field ✓ + R-1 ✓ + R-2 field ✓ (Intel scroll jank) + R-3 repo |
| **Hedef** | Intel Hz ≥12 smoke; arm64 ≥55 Hz | **CPF-3R-0…R-* |

---

## CPF-3R dalga tablosu

| Dalga | Odak | Verify |
|-------|------|--------|
| **R-0** | Hz + jank smoke kilidi | `verify-cpf3-fluidity-100-r0.mjs` ✓ · Intel field (Big Sur x86_64, bundled `paint_tick=ok`, 2560×1440) 
| **R-1** | Paint burst / wheel coalesce üretim | `verify-cpf3-fluidity-100-r1.mjs` ✓ (repo) |
| **R-2** | Intel scroll jank ölçüm | `verify-cpf3-fluidity-100-r2.mjs` ✓ · Intel field (scroll_jank_within_budget) |
| **R-3** | arm64 Hz / compositor present | `verify-cpf3-fluidity-100-r3.mjs` ✓ (repo) · arm64 field |
| **R-10** | Program-complete | (hedef) |

---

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