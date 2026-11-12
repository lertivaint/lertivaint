# Branch drift → Splunk saved search

Runs a Splunk saved search after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH=1`
- `SPLUNK_REST_URL`
- `SPLUNK_API_TOKEN`

## Dry-run

```bash
node scripts/bridge-branch-drift-splunk-saved-search.mjs --dry-run
```

Example: `branch-drift-splunk-saved-search.example.json`.
