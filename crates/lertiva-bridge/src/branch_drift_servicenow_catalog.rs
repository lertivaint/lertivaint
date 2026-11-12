//! ServiceNow catalog task for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftServicenowCatalogStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_servicenow_catalog_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TASK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_servicenow_catalog_status() -> BranchDriftServicenowCatalogStatus {
    BranchDriftServicenowCatalogStatus {
        bridge_script: "scripts/bridge-branch-drift-servicenow-catalog.mjs",
        verify_script: "scripts/verify-branch-drift-servicenow-catalog.mjs",
        example_path: "docs/deploy/branch-drift-servicenow-catalog.example.json",
        doc_path: "docs/deploy/branch-drift-servicenow-catalog.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TASK",
    }
}
