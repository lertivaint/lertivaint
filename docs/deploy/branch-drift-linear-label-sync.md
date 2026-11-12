# Branch drift → Linear label sync

Updates Linear issue labels after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_LINEAR_LABEL_SYNC=1`
- `LINEAR_API_KEY`

## Dry-run

```bash
node scripts/bridge-branch-drift-linear-label-sync.mjs --dry-run
```

Example: `branch-drift-linear-label-sync.example.json`.
