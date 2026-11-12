//! Sync PagerDuty on-call schedule tags when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftPagerdutyScheduleTagSyncStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_pagerduty_schedule_tag_sync_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_TAG_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_pagerduty_schedule_tag_sync_status() -> BranchDriftPagerdutyScheduleTagSyncStatus
{
    BranchDriftPagerdutyScheduleTagSyncStatus {
        bridge_script: "scripts/bridge-branch-drift-pagerduty-schedule-tag-sync.mjs",
        verify_script: "scripts/verify-branch-drift-pagerduty-schedule-tag-sync.mjs",
        example_path: "docs/deploy/branch-drift-pagerduty-schedule-tag-sync.example.json",
        doc_path: "docs/deploy/branch-drift-pagerduty-schedule-tag-sync.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_TAG_SYNC",
    }
}
