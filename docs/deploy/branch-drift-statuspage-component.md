# Branch drift → Statuspage component

Updates a Statuspage component after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_COMPONENT=1`
- `STATUSPAGE_API_KEY`
- `STATUSPAGE_PAGE_ID`

## Script

```bash
node scripts/bridge-branch-drift-statuspage-component.mjs --dry-run
```

Example: `branch-drift-statuspage-component.example.json`.
