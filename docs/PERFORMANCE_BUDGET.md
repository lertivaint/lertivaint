# Performans bütçeleri (Faz 3)

Kaynak sabitler: `crates/lertiva-core/src/perf_budget.rs`

| Metrik | Hedef | Faz 3 |
|--------|-------|-------|
| Sekme sayısı (soft max) | 32 | `ShellState::new_tab` hata |
| Bellek / sekme | 150 MB (uyarı) | Dokümantasyon |
| Chrome UI frame | 16 ms | Dokümantasyon |
| OSR submit → present (60 Hz) | **33 ms** | B5 — `OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS` |

CI: `node scripts/check-perf-budget.mjs` — sabitlerin varlığını doğrular.

## B5 (OSR → GPU)

Üst sınır: `perf_budget::OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS`. Gelecekte histogram/telemetry ile zorlanacak (B5.1).

Regresyon: Faz 3.5’te benchmark + telemetry.

## CPF-3 — Intel Big Sur CPU-OSR (günlük sürücü)

| Metrik | Hedef | Kod |
|--------|-------|-----|
| Kabuk canlı döngü (aktif sekme) | **16 ms** (~60 Hz istek) | `main.js` `OSR_LIVE_ACTIVE_MS` |
| `osr_paint_tick` örnekleme penceresi | 2 s | `OSR_FLUIDITY_WINDOW_SECS` |
| Smoke alt sınır `paint_tick_hz_estimate` | ≥ **12 Hz** (IPC maliyeti dahil) | `OSR_FLUIDITY_INTEL_MIN_HZ` |
| His “mid” (CPF-3R-5) | ≥ **30 Hz** | `OSR_FLUIDITY_INTEL_FELT_MID_HZ` |
| His “aspirational” (CPF-3R-5) | ≥ **45 Hz** | `OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ` |
| Nav/loading hızlı pump | 50 ms | `OSR_LIVE_FAST_INTERVAL_MS` |
| Wheel paint coalesce | **16 ms** | `OSR_WHEEL_COALESCE_MS` (CPF-3R-1) |
| Refresh paint burst | **56×16 ms** | `OSR_REFRESH_PAINT_BURST_*` |
| Scroll jank (wheel paint) | **>33 ms** sayılır; ≤**24**/60 s | `OSR_JANK_FRAME_BUDGET_MS` · `OSR_INTEL_SCROLL_JANK_MAX_PER_MIN` |

## CPF-3 — Apple Silicon compositor (arm64)

| Metrik | Hedef | Kod |
|--------|-------|-----|
| `compositor_present` örnekleme penceresi | 2 s | `OSR_FLUIDITY_WINDOW_SECS` |
| Smoke alt sınır `compositor_present_hz_estimate` | ≥ **55 Hz** | `OSR_FLUIDITY_ARM64_MIN_HZ` |
| Chrome vitrin hedefi | ≥ **60 Hz** | `OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ` |

Doğrulama: `node scripts/verify-cpf3-fluidity-100-r3.mjs` · operatör: `shell_osr_fluidity_status` (`arm64_present_hz_within_budget`). R-6: `verify-cpf3-fluidity-100-r6.mjs` · `arm64_chrome_hz_within_budget`; Intel x86_64: `intel_arm64_present_field_waiver`.

Doğrulama (Intel): `node scripts/verify-cpf3-fluidity-budget.mjs` · R-1: `verify-cpf3-fluidity-100-r1.mjs` · R-2: `verify-cpf3-fluidity-100-r2.mjs` · operatör: `invoke shell_osr_fluidity_status` (`scroll_jank_*`) veya `explorer-osr-smoke-result.json` içinde `paint_tick_hz_estimate`.

## CPF-3R-4 — Rakip rubriği (competitor-rubric)

| Metrik | Hedef | Kanıt |
|--------|-------|--------|
| Chrome referans Hz | **60** | `shell_osr_fluidity_status.chrome_reference_hz` |
| Hissedilen skor | profil tavanı (Intel **92**, arm64 **98**, düşük uç **85**) | `felt_fluidity_estimate_percent` |
| Intel 12 Hz kontrat tabanı | his **~54** (jank+coalesce OK) | `intel_min_hz_contract_felt_percent` fixture |
| Baseline snapshot | 3 senaryo ID | `shell_osr_fluidity_baseline_snapshot` |

Fixture: `testdata/osr/cpf3-fluidity-competitor-rubric-v1.json` · `verify-cpf3-fluidity-100-r4.mjs`
