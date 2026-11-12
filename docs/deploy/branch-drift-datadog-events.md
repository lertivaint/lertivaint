# Branch protection drift → Datadog Events

POST a Datadog event after drift dry-run (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_DATADOG_EVENTS` | Enable live Events API POST |
| `DATADOG_API_KEY` | Datadog API key |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-datadog-events.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-datadog-events`.

Example: `docs/deploy/branch-drift-datadog-events.example.json`.
