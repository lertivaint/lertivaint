# Branch drift Dynatrace event tag sync

When branch protection drift is detected, sync tags on Dynatrace custom events.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENT_TAG_SYNC=1`
- `DYNATRACE_API_TOKEN`
- `DYNATRACE_ENV_URL`

## Scripts

- `scripts/bridge-branch-drift-dynatrace-event-tag-sync.mjs`
- `scripts/verify-branch-drift-dynatrace-event-tag-sync.mjs`

## Example

See `branch-drift-dynatrace-event-tag-sync.example.json`.
