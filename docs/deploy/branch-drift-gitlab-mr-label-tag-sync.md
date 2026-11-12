# Branch drift GitLab MR label tag sync

When branch protection drift is detected, sync label tags on the compliance GitLab merge request.

## Environment

- `LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_TAG_SYNC=1`
- `GITLAB_API_TOKEN`
- `GITLAB_PROJECT_ID`

## Scripts

- `scripts/bridge-branch-drift-gitlab-mr-label-tag-sync.mjs`
- `scripts/verify-branch-drift-gitlab-mr-label-tag-sync.mjs`

## Example

See `branch-drift-gitlab-mr-label-tag-sync.example.json`.
