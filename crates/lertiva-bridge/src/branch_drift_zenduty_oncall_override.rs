//! Zenduty on-call override when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftZendutyOncallOverrideStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_zenduty_oncall_override_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_ZENDUTY_ONCALL_OVERRIDE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_zenduty_oncall_override_status() -> BranchDriftZendutyOncallOverrideStatus {
    BranchDriftZendutyOncallOverrideStatus {
        bridge_script: "scripts/bridge-branch-drift-zenduty-oncall-override.mjs",
        verify_script: "scripts/verify-branch-drift-zenduty-oncall-override.mjs",
        example_path: "docs/deploy/branch-drift-zenduty-oncall-override.example.json",
        doc_path: "docs/deploy/branch-drift-zenduty-oncall-override.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_ZENDUTY_ONCALL_OVERRIDE",
    }
}
