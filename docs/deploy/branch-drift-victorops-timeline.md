# Branch drift → VictorOps timeline

Posts a timeline entry after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE=1`
- `VICTOROPS_API_ID`
- `VICTOROPS_API_KEY`

## Script

```bash
node scripts/bridge-branch-drift-victorops-timeline.mjs --dry-run
```

Example: `branch-drift-victorops-timeline.example.json`.
