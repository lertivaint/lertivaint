# Branch drift → GitLab

Opens a GitLab issue after drift detect dry-run.

## Env

- `LERTIVAINT_BRANCH_DRIFT_GITLAB_ISSUE=1`
- `GITLAB_API_TOKEN`
- `GITLAB_PROJECT_ID`

## Script

```bash
node scripts/bridge-branch-drift-gitlab.mjs --dry-run
```

Example: `branch-drift-gitlab.example.json`.
