# Branch protection drift → PagerDuty

Route synthetic drift events to PagerDuty Events API v2 (spike — validates payload + drift dry-run).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_ROUTE` | Enable live POST |
| `PAGERDUTY_ROUTING_KEY` | Integration routing key |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/route-branch-drift-pagerduty.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-pagerduty`.

Example: `docs/deploy/branch-drift-pagerduty.example.json`.
