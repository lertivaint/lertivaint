# Branch drift → xMatters

Triggers an xMatters workflow after `detect-branch-protection-drift.mjs --dry-run`.

## Env

- `LERTIVAINT_BRANCH_DRIFT_XMATTERS_ROUTE=1`
- `XMATTERS_API_KEY`
- `XMATTERS_BASE_URL`

## Script

```bash
node scripts/bridge-branch-drift-xmatters.mjs --dry-run
```

Example: `branch-drift-xmatters.example.json`.
