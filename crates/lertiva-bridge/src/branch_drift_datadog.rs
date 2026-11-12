//! Datadog Events API v1 for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftDatadogEventsStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_datadog_events_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_DATADOG_EVENTS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_datadog_events_status() -> BranchDriftDatadogEventsStatus {
    BranchDriftDatadogEventsStatus {
        bridge_script: "scripts/bridge-branch-drift-datadog-events.mjs",
        verify_script: "scripts/verify-branch-drift-datadog-events.mjs",
        example_path: "docs/deploy/branch-drift-datadog-events.example.json",
        doc_path: "docs/deploy/branch-drift-datadog-events.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_DATADOG_EVENTS",
    }
}
