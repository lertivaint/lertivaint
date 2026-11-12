# Branch drift → PagerDuty schedule tag sync

Spike: when `detect-branch-protection-drift` reports drift, validate schedule tag payload against PagerDuty API credentials.

## Env

- `LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_TAG_SYNC=1`
- `PAGERDUTY_API_TOKEN` — REST API token (spike dry-run OK without)

## Scripts

- `scripts/bridge-branch-drift-pagerduty-schedule-tag-sync.mjs`
- `scripts/verify-branch-drift-pagerduty-schedule-tag-sync.mjs`

Example: `docs/deploy/branch-drift-pagerduty-schedule-tag-sync.example.json`
