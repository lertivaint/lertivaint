//! New Relic issue route for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftNewRelicIssueStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_newrelic_issue_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_NEWRELIC_ISSUE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_newrelic_issue_status() -> BranchDriftNewRelicIssueStatus {
    BranchDriftNewRelicIssueStatus {
        bridge_script: "scripts/bridge-branch-drift-newrelic-issue.mjs",
        verify_script: "scripts/verify-branch-drift-newrelic-issue.mjs",
        example_path: "docs/deploy/branch-drift-newrelic-issue.example.json",
        doc_path: "docs/deploy/branch-drift-newrelic-issue.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_ISSUE",
    }
}
