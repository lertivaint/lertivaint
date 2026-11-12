# Branch drift GitLab MR label sync

When branch protection drift is detected, sync labels on the tracking GitLab merge request.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_SYNC=1`
- `GITLAB_API_TOKEN`
- `GITLAB_PROJECT_ID`

## Scripts

- `scripts/bridge-branch-drift-gitlab-mr-label-sync.mjs`
- `scripts/verify-branch-drift-gitlab-mr-label-sync.mjs`

## Example

See `branch-drift-gitlab-mr-label-sync.example.json`.
