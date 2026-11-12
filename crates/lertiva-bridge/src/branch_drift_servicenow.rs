//! ServiceNow incident webhook for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftServicenowStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_servicenow_webhook_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_SERVICENOW_WEBHOOK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_servicenow_status() -> BranchDriftServicenowStatus {
    BranchDriftServicenowStatus {
        bridge_script: "scripts/bridge-branch-drift-servicenow.mjs",
        verify_script: "scripts/verify-branch-drift-servicenow.mjs",
        example_path: "docs/deploy/branch-drift-servicenow.example.json",
        doc_path: "docs/deploy/branch-drift-servicenow.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_SERVICENOW_WEBHOOK",
    }
}
