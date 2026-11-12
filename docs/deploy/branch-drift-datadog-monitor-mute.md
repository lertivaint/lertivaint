# Branch drift → Datadog monitor mute

Mutes a Datadog monitor after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_MUTE=1`
- `DATADOG_API_KEY`
- `DATADOG_APP_KEY`

## Dry-run

```bash
node scripts/bridge-branch-drift-datadog-monitor-mute.mjs --dry-run
```

Example: `branch-drift-datadog-monitor-mute.example.json`.
