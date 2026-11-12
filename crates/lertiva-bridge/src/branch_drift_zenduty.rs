//! Zenduty alert when branch protection drift is detected (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftZendutyStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_zenduty_webhook_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_ZENDUTY_WEBHOOK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_zenduty_status() -> BranchDriftZendutyStatus {
    BranchDriftZendutyStatus {
        bridge_script: "scripts/bridge-branch-drift-zenduty.mjs",
        verify_script: "scripts/verify-branch-drift-zenduty.mjs",
        example_path: "docs/deploy/branch-drift-zenduty.example.json",
        doc_path: "docs/deploy/branch-drift-zenduty.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_ZENDUTY_WEBHOOK",
    }
}
