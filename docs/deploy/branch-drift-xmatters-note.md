# Branch drift → xMatters bridge note

Adds a bridge note to an xMatters request after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_XMATTERS_BRIDGE_NOTE=1`
- `XMATTERS_API_KEY`
- `XMATTERS_BASE_URL`

## Script

```bash
node scripts/bridge-branch-drift-xmatters-note.mjs --dry-run
```

Example: `branch-drift-xmatters-note.example.json`.
