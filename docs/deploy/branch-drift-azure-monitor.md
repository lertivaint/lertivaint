# Branch protection drift → Azure Monitor

POST an Azure Monitor alert payload after drift dry-run (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_AZURE_MONITOR` | Enable live webhook POST |
| `AZURE_MONITOR_WEBHOOK_URL` | Logic App / webhook URL |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-azure-monitor.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-azure-monitor`.

Example: `docs/deploy/branch-drift-azure-monitor.example.json`.
