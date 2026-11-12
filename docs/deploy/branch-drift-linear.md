# Branch drift → Linear

Creates a Linear issue via webhook after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_LINEAR_WEBHOOK=1`
- `LINEAR_WEBHOOK_URL`
- `LINEAR_API_KEY`

## Script

```bash
node scripts/bridge-branch-drift-linear.mjs --dry-run
```

Example: `branch-drift-linear.example.json`.
