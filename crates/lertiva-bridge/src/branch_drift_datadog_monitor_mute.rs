//! Mute Datadog monitor during branch protection drift remediation.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftDatadogMonitorMuteStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_datadog_monitor_mute_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_MUTE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_datadog_monitor_mute_status() -> BranchDriftDatadogMonitorMuteStatus {
    BranchDriftDatadogMonitorMuteStatus {
        bridge_script: "scripts/bridge-branch-drift-datadog-monitor-mute.mjs",
        verify_script: "scripts/verify-branch-drift-datadog-monitor-mute.mjs",
        example_path: "docs/deploy/branch-drift-datadog-monitor-mute.example.json",
        doc_path: "docs/deploy/branch-drift-datadog-monitor-mute.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_MUTE",
    }
}
