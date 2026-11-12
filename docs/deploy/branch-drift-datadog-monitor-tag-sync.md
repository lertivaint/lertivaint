# Branch drift Datadog monitor tag sync

When branch protection drift is detected, sync tags on the compliance Datadog monitor.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_TAG_SYNC=1`
- `DATADOG_API_KEY`
- `DATADOG_APP_KEY`

## Scripts

- `scripts/bridge-branch-drift-datadog-monitor-tag-sync.mjs`
- `scripts/verify-branch-drift-datadog-monitor-tag-sync.mjs`

## Example

See `branch-drift-datadog-monitor-tag-sync.example.json`.
