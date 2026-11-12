//! PagerDuty schedule override bridge for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftPagerdutyScheduleStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_pagerduty_schedule_override_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_OVERRIDE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_pagerduty_schedule_status() -> BranchDriftPagerdutyScheduleStatus {
    BranchDriftPagerdutyScheduleStatus {
        bridge_script: "scripts/bridge-branch-drift-pagerduty-schedule.mjs",
        verify_script: "scripts/verify-branch-drift-pagerduty-schedule.mjs",
        example_path: "docs/deploy/branch-drift-pagerduty-schedule.example.json",
        doc_path: "docs/deploy/branch-drift-pagerduty-schedule.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_OVERRIDE",
    }
}
