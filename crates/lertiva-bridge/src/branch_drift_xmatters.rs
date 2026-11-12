//! xMatters workflow trigger for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftXmattersStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_xmatters_route_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_XMATTERS_ROUTE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_xmatters_status() -> BranchDriftXmattersStatus {
    BranchDriftXmattersStatus {
        bridge_script: "scripts/bridge-branch-drift-xmatters.mjs",
        verify_script: "scripts/verify-branch-drift-xmatters.mjs",
        example_path: "docs/deploy/branch-drift-xmatters.example.json",
        doc_path: "docs/deploy/branch-drift-xmatters.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_XMATTERS_ROUTE",
    }
}
