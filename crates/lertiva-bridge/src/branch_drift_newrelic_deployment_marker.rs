//! Post New Relic deployment marker when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftNewrelicDeploymentMarkerStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_newrelic_deployment_marker_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_NEWRELIC_DEPLOYMENT_MARKER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_newrelic_deployment_marker_status() -> BranchDriftNewrelicDeploymentMarkerStatus
{
    BranchDriftNewrelicDeploymentMarkerStatus {
        bridge_script: "scripts/bridge-branch-drift-newrelic-deployment-marker.mjs",
        verify_script: "scripts/verify-branch-drift-newrelic-deployment-marker.mjs",
        example_path: "docs/deploy/branch-drift-newrelic-deployment-marker.example.json",
        doc_path: "docs/deploy/branch-drift-newrelic-deployment-marker.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_DEPLOYMENT_MARKER",
    }
}
