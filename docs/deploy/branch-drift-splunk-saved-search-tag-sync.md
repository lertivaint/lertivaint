# Branch drift Splunk saved search tag sync

When branch protection drift is detected, sync tags on the Splunk saved search used for compliance tracking.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH_TAG_SYNC=1`
- `SPLUNK_REST_URL`
- `SPLUNK_API_TOKEN`

## Scripts

- `scripts/bridge-branch-drift-splunk-saved-search-tag-sync.mjs`
- `scripts/verify-branch-drift-splunk-saved-search-tag-sync.mjs`

## Example

See `branch-drift-splunk-saved-search-tag-sync.example.json`.
