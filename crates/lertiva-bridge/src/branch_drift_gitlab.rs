//! GitLab issue route for branch protection drift.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftGitlabStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_gitlab_issue_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_GITLAB_ISSUE")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_gitlab_status() -> BranchDriftGitlabStatus {
    BranchDriftGitlabStatus {
        bridge_script: "scripts/bridge-branch-drift-gitlab.mjs",
        verify_script: "scripts/verify-branch-drift-gitlab.mjs",
        example_path: "docs/deploy/branch-drift-gitlab.example.json",
        doc_path: "docs/deploy/branch-drift-gitlab.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_GITLAB_ISSUE",
    }
}
