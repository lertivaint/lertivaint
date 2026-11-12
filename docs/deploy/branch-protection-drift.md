# Branch protection drift detection

Compare `branch-protection-environment-link.json` required checks with GitHub `GET .../branches/main/protection`.

## Usage

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
```

Live detect (CI): set `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT=1` and `GITHUB_REPOSITORY`.

HTTP: `GET /v1/status/branch-protection-drift`.
