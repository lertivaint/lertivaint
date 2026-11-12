//! Linear issue webhook for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftLinearStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_linear_webhook_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_LINEAR_WEBHOOK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_linear_status() -> BranchDriftLinearStatus {
    BranchDriftLinearStatus {
        bridge_script: "scripts/bridge-branch-drift-linear.mjs",
        verify_script: "scripts/verify-branch-drift-linear.mjs",
        example_path: "docs/deploy/branch-drift-linear.example.json",
        doc_path: "docs/deploy/branch-drift-linear.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_LINEAR_WEBHOOK",
    }
}
