# Branch drift → ServiceNow catalog task

Opens a ServiceNow catalog task after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TASK=1`
- `SERVICENOW_INSTANCE_URL`
- `SERVICENOW_WEBHOOK_SECRET`

## Dry-run

```bash
node scripts/bridge-branch-drift-servicenow-catalog.mjs --dry-run
```

Example: `branch-drift-servicenow-catalog.example.json`.
