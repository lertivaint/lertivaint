//! Documented performance budgets (see `docs/PERFORMANCE_BUDGET.md`).

/// Default max open tabs in shell (soft limit).
pub const MAX_TABS_DEFAULT: usize = 32;

/// Target memory per tab (MB) before user warning — not enforced in Faz 3.
pub const TAB_MEMORY_BUDGET_MB: u32 = 150;

/// Main-thread frame budget (ms) for chrome UI work per tick.
pub const MAIN_THREAD_FRAME_BUDGET_MS: u32 = 16;
