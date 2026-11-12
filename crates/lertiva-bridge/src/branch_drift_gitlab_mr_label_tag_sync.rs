//! Sync GitLab merge request label tags when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftGitlabMrLabelTagSyncStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_gitlab_mr_label_tag_sync_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_TAG_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_gitlab_mr_label_tag_sync_status() -> BranchDriftGitlabMrLabelTagSyncStatus {
    BranchDriftGitlabMrLabelTagSyncStatus {
        bridge_script: "scripts/bridge-branch-drift-gitlab-mr-label-tag-sync.mjs",
        verify_script: "scripts/verify-branch-drift-gitlab-mr-label-tag-sync.mjs",
        example_path: "docs/deploy/branch-drift-gitlab-mr-label-tag-sync.example.json",
        doc_path: "docs/deploy/branch-drift-gitlab-mr-label-tag-sync.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_TAG_SYNC",
    }
}
