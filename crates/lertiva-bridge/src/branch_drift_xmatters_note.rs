//! xMatters bridge note for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftXmattersNoteStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_xmatters_bridge_note_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_XMATTERS_BRIDGE_NOTE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_xmatters_note_status() -> BranchDriftXmattersNoteStatus {
    BranchDriftXmattersNoteStatus {
        bridge_script: "scripts/bridge-branch-drift-xmatters-note.mjs",
        verify_script: "scripts/verify-branch-drift-xmatters-note.mjs",
        example_path: "docs/deploy/branch-drift-xmatters-note.example.json",
        doc_path: "docs/deploy/branch-drift-xmatters-note.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_XMATTERS_BRIDGE_NOTE",
    }
}
