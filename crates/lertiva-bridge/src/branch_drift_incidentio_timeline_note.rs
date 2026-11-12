//! Incident.io timeline note for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftIncidentioTimelineNoteStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_incidentio_timeline_note_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_TIMELINE_NOTE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_incidentio_timeline_note_status() -> BranchDriftIncidentioTimelineNoteStatus {
    BranchDriftIncidentioTimelineNoteStatus {
        bridge_script: "scripts/bridge-branch-drift-incidentio-timeline-note.mjs",
        verify_script: "scripts/verify-branch-drift-incidentio-timeline-note.mjs",
        example_path: "docs/deploy/branch-drift-incidentio-timeline-note.example.json",
        doc_path: "docs/deploy/branch-drift-incidentio-timeline-note.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_TIMELINE_NOTE",
    }
}
