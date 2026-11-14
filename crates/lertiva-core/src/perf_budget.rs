//! Documented performance budgets (see `docs/PERFORMANCE_BUDGET.md`).

/// Default max open tabs in shell (soft limit).
pub const MAX_TABS_DEFAULT: usize = 32;

/// Target memory per tab (MB) before user warning — not enforced in Faz 3.
pub const TAB_MEMORY_BUDGET_MB: u32 = 150;

/// Main-thread frame budget (ms) for chrome UI work per tick.
pub const MAIN_THREAD_FRAME_BUDGET_MS: u32 = 16;

/// OSR frame submit → present (ms) at 60 Hz — B5 product gate (documented; not enforced in-process yet).
pub const OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS: u32 = 33;

/// IPC JSON decode (µs) — browser process budget per envelope (C1 D100).
pub const IPC_DECODE_BUDGET_US: u32 = 500;

/// Renderer navigation commit → browser ack (ms) — üretim üst sınır (C1 D100).
pub const NAVIGATION_COMMIT_BUDGET_MS: u32 = 2_500;

/// Site policy + mixed-content evaluation (µs) per request (C1 D100).
pub const POLICY_EVAL_BUDGET_US: u32 = 200;

/// C1 derinleştirme — tüm çekirdek bütçe sabitleri tanımlı.
pub fn c1_perf_budget_competitor_gate() -> bool {
    MAX_TABS_DEFAULT >= 8
        && TAB_MEMORY_BUDGET_MB >= 64
        && MAIN_THREAD_FRAME_BUDGET_MS <= 16
        && OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS <= 33
        && IPC_DECODE_BUDGET_US > 0
        && NAVIGATION_COMMIT_BUDGET_MS > 0
        && POLICY_EVAL_BUDGET_US > 0
}
