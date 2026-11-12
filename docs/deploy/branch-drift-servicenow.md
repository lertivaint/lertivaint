# Branch drift → ServiceNow

Opens a ServiceNow incident via inbound webhook after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_SERVICENOW_WEBHOOK=1`
- `SERVICENOW_INSTANCE_URL`
- `SERVICENOW_WEBHOOK_SECRET`

## Script

```bash
node scripts/bridge-branch-drift-servicenow.mjs --dry-run
```

Example: `branch-drift-servicenow.example.json`.
