//! Sync Opsgenie escalation tags when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftOpsgenieEscalationTagSyncStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_opsgenie_escalation_tag_sync_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION_TAG_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_opsgenie_escalation_tag_sync_status(
) -> BranchDriftOpsgenieEscalationTagSyncStatus {
    BranchDriftOpsgenieEscalationTagSyncStatus {
        bridge_script: "scripts/bridge-branch-drift-opsgenie-escalation-tag-sync.mjs",
        verify_script: "scripts/verify-branch-drift-opsgenie-escalation-tag-sync.mjs",
        example_path: "docs/deploy/branch-drift-opsgenie-escalation-tag-sync.example.json",
        doc_path: "docs/deploy/branch-drift-opsgenie-escalation-tag-sync.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION_TAG_SYNC",
    }
}
