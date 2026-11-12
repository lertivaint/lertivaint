//! Opsgenie escalation policy bridge for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftOpsgenieEscalationStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_opsgenie_escalation_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_opsgenie_escalation_status() -> BranchDriftOpsgenieEscalationStatus {
    BranchDriftOpsgenieEscalationStatus {
        bridge_script: "scripts/bridge-branch-drift-opsgenie-escalation.mjs",
        verify_script: "scripts/verify-branch-drift-opsgenie-escalation.mjs",
        example_path: "docs/deploy/branch-drift-opsgenie-escalation.example.json",
        doc_path: "docs/deploy/branch-drift-opsgenie-escalation.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION",
    }
}
