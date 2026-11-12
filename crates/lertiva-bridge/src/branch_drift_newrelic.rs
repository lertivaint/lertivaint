//! New Relic Events API for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftNewRelicEventsStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_newrelic_events_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENTS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_newrelic_events_status() -> BranchDriftNewRelicEventsStatus {
    BranchDriftNewRelicEventsStatus {
        bridge_script: "scripts/bridge-branch-drift-newrelic-events.mjs",
        verify_script: "scripts/verify-branch-drift-newrelic-events.mjs",
        example_path: "docs/deploy/branch-drift-newrelic-events.example.json",
        doc_path: "docs/deploy/branch-drift-newrelic-events.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENTS",
    }
}
