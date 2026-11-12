# Branch drift Jira component sync

When branch protection drift is detected, sync Jira issue components for the compliance tracker.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_SYNC=1`
- `JIRA_BASE_URL`
- `JIRA_API_TOKEN`

## Scripts

- `scripts/bridge-branch-drift-jira-component-sync.mjs`
- `scripts/verify-branch-drift-jira-component-sync.mjs`

## Example

See `branch-drift-jira-component-sync.example.json`.
