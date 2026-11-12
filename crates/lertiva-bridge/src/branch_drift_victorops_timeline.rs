//! VictorOps timeline entry for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftVictoropsTimelineStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_victorops_timeline_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_victorops_timeline_status() -> BranchDriftVictoropsTimelineStatus {
    BranchDriftVictoropsTimelineStatus {
        bridge_script: "scripts/bridge-branch-drift-victorops-timeline.mjs",
        verify_script: "scripts/verify-branch-drift-victorops-timeline.mjs",
        example_path: "docs/deploy/branch-drift-victorops-timeline.example.json",
        doc_path: "docs/deploy/branch-drift-victorops-timeline.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE",
    }
}
