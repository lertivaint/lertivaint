# Branch drift → Jira

Creates a Jira issue after `detect-branch-protection-drift.mjs --dry-run`.

## Env

- `LERTIVAINT_BRANCH_DRIFT_JIRA_ISSUE=1`
- `JIRA_BASE_URL`
- `JIRA_API_TOKEN`

## Script

```bash
node scripts/bridge-branch-drift-jira.mjs --dry-run
```

Example: `branch-drift-jira.example.json`.
