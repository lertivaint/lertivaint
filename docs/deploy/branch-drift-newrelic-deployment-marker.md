# Branch drift → New Relic deployment marker

Creates a New Relic deployment marker after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_NEWRELIC_DEPLOYMENT_MARKER=1`
- `NEW_RELIC_API_KEY`
- `NEW_RELIC_ACCOUNT_ID`

## Dry-run

```bash
node scripts/bridge-branch-drift-newrelic-deployment-marker.mjs --dry-run
```

Example: `branch-drift-newrelic-deployment-marker.example.json`.
