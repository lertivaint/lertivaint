//! Statuspage component update when branch protection drift is checked.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftStatuspageStatus {
    pub update_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_update_key: &'static str,
}

pub fn branch_drift_statuspage_update_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_UPDATE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_statuspage_status() -> BranchDriftStatuspageStatus {
    BranchDriftStatuspageStatus {
        update_script: "scripts/update-branch-drift-statuspage.mjs",
        verify_script: "scripts/verify-branch-drift-statuspage.mjs",
        example_path: "docs/deploy/branch-drift-statuspage.example.json",
        doc_path: "docs/deploy/branch-drift-statuspage.md",
        env_update_key: "LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_UPDATE",
    }
}
