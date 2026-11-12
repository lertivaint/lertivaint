# Branch protection drift → Opsgenie

Create Opsgenie alert when drift detect runs (spike validates payload + drift dry-run).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_OPSGENIE_BRIDGE` | Enable live create |
| `OPSGENIE_API_KEY` | Opsgenie API key |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-opsgenie.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-opsgenie`.

Example: `docs/deploy/branch-drift-opsgenie.example.json`.
