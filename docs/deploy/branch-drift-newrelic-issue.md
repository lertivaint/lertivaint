# Branch drift → New Relic issue

Opens a New Relic issue after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_NEWRELIC_ISSUE=1`
- `NEW_RELIC_API_KEY`
- `NEW_RELIC_ACCOUNT_ID`

## Script

```bash
node scripts/bridge-branch-drift-newrelic-issue.mjs --dry-run
```

Example: `branch-drift-newrelic-issue.example.json`.
