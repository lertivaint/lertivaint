//! Documented performance budgets (see `docs/PERFORMANCE_BUDGET.md`).

/// Default max open tabs in shell (soft limit).
pub const MAX_TABS_DEFAULT: usize = 32;

/// Target memory per tab (MB) before user warning — not enforced in Faz 3.
pub const TAB_MEMORY_BUDGET_MB: u32 = 150;

/// Main-thread frame budget (ms) for chrome UI work per tick.
pub const MAIN_THREAD_FRAME_BUDGET_MS: u32 = 16;

/// OSR frame submit → present (ms) at 60 Hz — B5 product gate (documented; not enforced in-process yet).
pub const OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS: u32 = 33;

/// Wheel / scroll paint coalesce (CPF-3R-1); aligns with `main.js` `OSR_WHEEL_COALESCE_MS`.
pub const OSR_WHEEL_COALESCE_MS: u32 = 16;

/// Cmd+R / refresh_tab burst (CPF-3R-1).
pub const OSR_REFRESH_PAINT_BURST_TICKS: u32 = 56;
pub const OSR_REFRESH_PAINT_BURST_INTERVAL_MS: u32 = 16;

/// Wheel paint path slower than submit→present budget counts as scroll jank (CPF-3R-2).
pub const OSR_JANK_FRAME_BUDGET_MS: u32 = 33;
/// Intel CPU-OSR: slow wheel ticks per 60 s window (smoke/telemetry gate).
pub const OSR_INTEL_SCROLL_JANK_MAX_PER_MIN: u32 = 24;

/// Intel CPU-OSR contract Hz smoke floor (CPF-3R-0).
pub const OSR_FLUIDITY_INTEL_MIN_HZ: f64 = 12.0;
/// Intel his “mid” tier (CPF-3R-5); günlük sürücü hedefi, kontrat değil.
pub const OSR_FLUIDITY_INTEL_FELT_MID_HZ: f64 = 30.0;
/// Intel his üst bant (CPF-3R-5); Chrome’a yaklaşım ölçümü, Intel profil tavanı ~92.
pub const OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ: f64 = 45.0;

/// Apple Silicon compositor present Hz smoke floor (CPF-3R-3); ≥55–60 Hz vitrin hedefi.
pub const OSR_FLUIDITY_ARM64_MIN_HZ: f64 = 55.0;
/// Chrome vitrin referansı — arm64 compositor present hedefi (CPF-3R-6).
pub const OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ: f64 = 60.0;
