# Branch drift Azure DevOps work item label sync

When branch protection drift is detected, sync labels on the tracking Azure DevOps work item.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM_LABEL_SYNC=1`
- `AZURE_DEVOPS_PAT`
- `AZURE_DEVOPS_ORG`
- `AZURE_DEVOPS_PROJECT`

## Scripts

- `scripts/bridge-branch-drift-azure-devops-work-item-label-sync.mjs`
- `scripts/verify-branch-drift-azure-devops-work-item-label-sync.mjs`

## Example

See `branch-drift-azure-devops-work-item-label-sync.example.json`.
