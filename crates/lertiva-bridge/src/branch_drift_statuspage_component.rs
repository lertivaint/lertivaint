//! Statuspage component status route for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftStatuspageComponentStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_statuspage_component_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_COMPONENT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_statuspage_component_status() -> BranchDriftStatuspageComponentStatus {
    BranchDriftStatuspageComponentStatus {
        bridge_script: "scripts/bridge-branch-drift-statuspage-component.mjs",
        verify_script: "scripts/verify-branch-drift-statuspage-component.mjs",
        example_path: "docs/deploy/branch-drift-statuspage-component.example.json",
        doc_path: "docs/deploy/branch-drift-statuspage-component.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_COMPONENT",
    }
}
