//! Sync Dynatrace event tags when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftDynatraceEventTagSyncStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_dynatrace_event_tag_sync_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENT_TAG_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_dynatrace_event_tag_sync_status() -> BranchDriftDynatraceEventTagSyncStatus {
    BranchDriftDynatraceEventTagSyncStatus {
        bridge_script: "scripts/bridge-branch-drift-dynatrace-event-tag-sync.mjs",
        verify_script: "scripts/verify-branch-drift-dynatrace-event-tag-sync.mjs",
        example_path: "docs/deploy/branch-drift-dynatrace-event-tag-sync.example.json",
        doc_path: "docs/deploy/branch-drift-dynatrace-event-tag-sync.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENT_TAG_SYNC",
    }
}
