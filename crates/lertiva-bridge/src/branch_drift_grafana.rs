//! Grafana alert provisioning when branch protection drifts (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftGrafanaAlertStatus {
    pub apply_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_alert_key: &'static str,
}

pub fn branch_drift_grafana_alert_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_GRAFANA_ALERT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_grafana_alert_status() -> BranchDriftGrafanaAlertStatus {
    BranchDriftGrafanaAlertStatus {
        apply_script: "scripts/apply-branch-drift-grafana-alert.mjs",
        verify_script: "scripts/verify-branch-drift-grafana-alert.mjs",
        example_path: "docs/grafana/branch-drift-alert.example.yaml",
        doc_path: "docs/deploy/branch-drift-grafana-alert.md",
        env_alert_key: "LERTIVAINT_BRANCH_DRIFT_GRAFANA_ALERT",
    }
}
