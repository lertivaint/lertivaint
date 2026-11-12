//! Splunk HTTP Event Collector (HEC) for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftSplunkHecStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_splunk_hec_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_SPLUNK_HEC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_splunk_hec_status() -> BranchDriftSplunkHecStatus {
    BranchDriftSplunkHecStatus {
        bridge_script: "scripts/bridge-branch-drift-splunk-hec.mjs",
        verify_script: "scripts/verify-branch-drift-splunk-hec.mjs",
        example_path: "docs/deploy/branch-drift-splunk-hec.example.json",
        doc_path: "docs/deploy/branch-drift-splunk-hec.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_SPLUNK_HEC",
    }
}
