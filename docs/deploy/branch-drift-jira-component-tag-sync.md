# Branch drift Jira component tag sync

When branch protection drift is detected, sync component tags on the compliance Jira issue.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_TAG_SYNC=1`
- `JIRA_BASE_URL`
- `JIRA_API_TOKEN`

## Scripts

- `scripts/bridge-branch-drift-jira-component-tag-sync.mjs`
- `scripts/verify-branch-drift-jira-component-tag-sync.mjs`

## Example

See `branch-drift-jira-component-tag-sync.example.json`.
