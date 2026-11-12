//! Sync Jira component labels when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftJiraComponentSyncStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_jira_component_sync_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_jira_component_sync_status() -> BranchDriftJiraComponentSyncStatus {
    BranchDriftJiraComponentSyncStatus {
        bridge_script: "scripts/bridge-branch-drift-jira-component-sync.mjs",
        verify_script: "scripts/verify-branch-drift-jira-component-sync.mjs",
        example_path: "docs/deploy/branch-drift-jira-component-sync.example.json",
        doc_path: "docs/deploy/branch-drift-jira-component-sync.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_SYNC",
    }
}
