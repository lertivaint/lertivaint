# Branch protection drift → Statuspage

Update a Statuspage component after drift dry-run succeeds (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_UPDATE` | Enable live API update |
| `STATUSPAGE_API_KEY` | Statuspage API key |
| `STATUSPAGE_PAGE_ID` | Page id |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/update-branch-drift-statuspage.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-statuspage`.

Example: `docs/deploy/branch-drift-statuspage.example.json`.
