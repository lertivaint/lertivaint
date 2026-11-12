//! incident.io alert webhook when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftIncidentIoStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_incidentio_webhook_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_WEBHOOK")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_incidentio_status() -> BranchDriftIncidentIoStatus {
    BranchDriftIncidentIoStatus {
        bridge_script: "scripts/bridge-branch-drift-incidentio.mjs",
        verify_script: "scripts/verify-branch-drift-incidentio.mjs",
        example_path: "docs/deploy/branch-drift-incidentio.example.json",
        doc_path: "docs/deploy/branch-drift-incidentio.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_WEBHOOK",
    }
}
