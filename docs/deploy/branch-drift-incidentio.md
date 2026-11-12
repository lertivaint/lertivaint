# Branch protection drift → incident.io

POST an incident.io alert webhook after drift dry-run succeeds (spike).

## Env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_WEBHOOK` | Enable live webhook POST |
| `INCIDENT_IO_WEBHOOK_URL` | incident.io incoming webhook URL |
| `LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT` | Drift detect prerequisite |

## Commands

```bash
node scripts/detect-branch-protection-drift.mjs --dry-run
node scripts/bridge-branch-drift-incidentio.mjs --dry-run
```

HTTP: `GET /v1/status/branch-drift-incidentio`.

Example: `docs/deploy/branch-drift-incidentio.example.json`.
