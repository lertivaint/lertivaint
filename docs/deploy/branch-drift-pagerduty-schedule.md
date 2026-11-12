# Branch drift → PagerDuty schedule override

Applies a on-call schedule override after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_OVERRIDE=1`
- `PAGERDUTY_ROUTING_KEY`

## Script

```bash
node scripts/bridge-branch-drift-pagerduty-schedule.mjs --dry-run
```

Example: `branch-drift-pagerduty-schedule.example.json`.
