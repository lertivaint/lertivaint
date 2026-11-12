//! Opsgenie alert bridge when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftOpsgenieStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_opsgenie_bridge_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_OPSGENIE_BRIDGE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_opsgenie_status() -> BranchDriftOpsgenieStatus {
    BranchDriftOpsgenieStatus {
        bridge_script: "scripts/bridge-branch-drift-opsgenie.mjs",
        verify_script: "scripts/verify-branch-drift-opsgenie.mjs",
        example_path: "docs/deploy/branch-drift-opsgenie.example.json",
        doc_path: "docs/deploy/branch-drift-opsgenie.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_OPSGENIE_BRIDGE",
    }
}
