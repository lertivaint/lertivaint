# Branch protection drift → Zenduty

Open a Zenduty alert after drift dry-run succeeds (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_ZENDUTY_WEBHOOK` | Enable live alert API |
| `ZENDUTY_INTEGRATION_KEY` | Zenduty integration key |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-zenduty.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-zenduty`.

Example: `docs/deploy/branch-drift-zenduty.example.json`.
