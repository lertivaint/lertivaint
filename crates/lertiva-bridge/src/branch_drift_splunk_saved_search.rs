//! Trigger Splunk saved search when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftSplunkSavedSearchStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_splunk_saved_search_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_splunk_saved_search_status() -> BranchDriftSplunkSavedSearchStatus {
    BranchDriftSplunkSavedSearchStatus {
        bridge_script: "scripts/bridge-branch-drift-splunk-saved-search.mjs",
        verify_script: "scripts/verify-branch-drift-splunk-saved-search.mjs",
        example_path: "docs/deploy/branch-drift-splunk-saved-search.example.json",
        doc_path: "docs/deploy/branch-drift-splunk-saved-search.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH",
    }
}
