//! Sync Azure DevOps work item labels when branch protection drift is detected.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BranchDriftAzureDevopsWorkItemLabelSyncStatus {
    pub bridge_script: &'static str,
    pub verify_script: &'static str,
    pub example_path: &'static str,
    pub doc_path: &'static str,
    pub env_bridge_key: &'static str,
}

pub fn branch_drift_azure_devops_work_item_label_sync_enabled() -> bool {
    std::env::var("LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM_LABEL_SYNC")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn branch_drift_azure_devops_work_item_label_sync_status(
) -> BranchDriftAzureDevopsWorkItemLabelSyncStatus {
    BranchDriftAzureDevopsWorkItemLabelSyncStatus {
        bridge_script: "scripts/bridge-branch-drift-azure-devops-work-item-label-sync.mjs",
        verify_script: "scripts/verify-branch-drift-azure-devops-work-item-label-sync.mjs",
        example_path: "docs/deploy/branch-drift-azure-devops-work-item-label-sync.example.json",
        doc_path: "docs/deploy/branch-drift-azure-devops-work-item-label-sync.md",
        env_bridge_key: "LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM_LABEL_SYNC",
    }
}
