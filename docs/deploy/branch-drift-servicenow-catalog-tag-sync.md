# Branch drift ServiceNow catalog tag sync

When branch protection drift is detected, sync tags on the compliance ServiceNow catalog item.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TAG_SYNC=1`
- `SERVICENOW_INSTANCE_URL`
- `SERVICENOW_WEBHOOK_SECRET`

## Scripts

- `scripts/bridge-branch-drift-servicenow-catalog-tag-sync.mjs`
- `scripts/verify-branch-drift-servicenow-catalog-tag-sync.mjs`

## Example

See `branch-drift-servicenow-catalog-tag-sync.example.json`.
