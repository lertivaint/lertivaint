# Branch protection drift → New Relic Events

POST a custom event to New Relic after drift dry-run (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENTS` | Enable live Events POST |
| `NEW_RELIC_INSERT_KEY` | Insert / license key |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-newrelic-events.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-newrelic-events`.

Example: `docs/deploy/branch-drift-newrelic-events.example.json`.
