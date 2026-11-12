//! Azure Monitor alert webhook for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftAzureMonitorStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_azure_monitor_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_AZURE_MONITOR")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_azure_monitor_status() -> BranchDriftAzureMonitorStatus {
    BranchDriftAzureMonitorStatus {
        bridge_script: "scripts/bridge-branch-drift-azure-monitor.mjs",
        verify_script: "scripts/verify-branch-drift-azure-monitor.mjs",
        example_path: "docs/deploy/branch-drift-azure-monitor.example.json",
        doc_path: "docs/deploy/branch-drift-azure-monitor.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_AZURE_MONITOR",
    }
}
