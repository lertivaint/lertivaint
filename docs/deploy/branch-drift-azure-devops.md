# Branch drift → Azure DevOps

Creates an Azure DevOps work item after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM=1`
- `AZURE_DEVOPS_PAT`
- `AZURE_DEVOPS_ORG`
- `AZURE_DEVOPS_PROJECT`

## Script

```bash
node scripts/bridge-branch-drift-azure-devops.mjs --dry-run
```

Example: `branch-drift-azure-devops.example.json`.
