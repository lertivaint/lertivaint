//! Sumo Logic HTTP collector for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftSumoLogicStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_sumo_logic_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_sumo_logic_status() -> BranchDriftSumoLogicStatus {
    BranchDriftSumoLogicStatus {
        bridge_script: "scripts/bridge-branch-drift-sumo-logic.mjs",
        verify_script: "scripts/verify-branch-drift-sumo-logic.mjs",
        example_path: "docs/deploy/branch-drift-sumo-logic.example.json",
        doc_path: "docs/deploy/branch-drift-sumo-logic.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC",
    }
}
